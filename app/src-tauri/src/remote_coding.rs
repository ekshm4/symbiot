//! One unprivileged coding helper per selected SSH connection generation.
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::{Arc, Mutex};
use serde_json::{json, Value};
use tauri::State;
use crate::{agent::AgentState, ssh::SshTarget};

const HELPER: &str = "/usr/lib/symbiot-gpt/symbiot-coding-helper --stdio";
const MAX_LINE: u64 = 4 * 1024 * 1024;

#[derive(Clone, Default)]
pub struct RemoteCodingState(Arc<Mutex<Option<Session>>>);

struct Session {
    generation: String,
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
}

impl Drop for Session {
    fn drop(&mut self) { let _ = self.child.kill(); let _ = self.child.wait(); }
}

impl RemoteCodingState {
    pub(crate) fn close(&self) { if let Ok(mut guard)=self.0.lock(){guard.take();} }
    fn call(&self, generation: &str, target: SshTarget, op: &str, args: Value) -> Result<Value,String> {
        if op.len()>64 || !op.bytes().all(|b|b.is_ascii_lowercase()||b==b'_') {
            return Err("Invalid coding operation.".into());
        }
        let mut guard=self.0.lock().map_err(|e|e.to_string())?;
        if guard.as_mut().is_some_and(|s|s.generation!=generation || s.child.try_wait().ok().flatten().is_some()) {guard.take();}
        if guard.is_none() {
            target.validate()?;
            let mut child=Command::new("ssh").args(target.args(HELPER))
                .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null())
                .spawn().map_err(|e|format!("Could not start SSH coding helper: {e}"))?;
            let input=child.stdin.take().ok_or("SSH has no input")?;
            let output=BufReader::new(child.stdout.take().ok_or("SSH has no output")?);
            *guard=Some(Session{generation:generation.into(),child,input,output});
        }
        let session=guard.as_mut().expect("opened");
        let request=json!({"version":1,"op":op,"args":args}).to_string();
        if request.len() as u64>MAX_LINE {return Err("Coding request is too large.".into());}
        writeln!(session.input,"{request}").and_then(|_|session.input.flush()).map_err(|e|format!("SSH coding helper closed: {e}"))?;
        let mut line=String::new();
        let count=(&mut session.output).take(MAX_LINE+1).read_line(&mut line).map_err(|e|e.to_string())?;
        if count==0 || count as u64>MAX_LINE || !line.ends_with('\n') {guard.take();return Err("SSH coding helper disconnected or sent an oversized answer.".into());}
        let result:Value=serde_json::from_str(&line).map_err(|_|"SSH coding helper sent an invalid answer.")?;
        if result["ok"]==true {Ok(result["value"].clone())}
        else {Err(result["error"].as_str().unwrap_or("Remote coding operation failed.").to_string())}
    }
}

#[tauri::command]
pub async fn remote_coding_call(state:State<'_,RemoteCodingState>,agent:State<'_,AgentState>,connection_id:String,op:String,args:Value)->Result<Value,String>{
    let state=state.inner().clone();let agent=agent.inner().clone();
    tauri::async_runtime::spawn_blocking(move||{
        let _transition=agent.lock_transition()?;
        let target=agent.coding_target(&connection_id)?;
        state.call(&connection_id,target,&op,args)
    }).await.map_err(|e|e.to_string())?
}

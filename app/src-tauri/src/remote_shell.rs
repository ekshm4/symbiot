//! Human-only interactive SSH PTY. AI calls never reach this service.
use std::{collections::VecDeque, fs::File, io::{Read,Write}, os::{fd::{AsRawFd,FromRawFd},unix::process::CommandExt}, process::{Child,Command,Stdio}, sync::{Arc,Mutex,atomic::{AtomicBool,Ordering}}, time::Duration};
use serde_json::{json,Value};
use tauri::State;
use crate::agent::AgentState;

#[derive(Clone,Default)]
pub struct RemoteShellState(Arc<Mutex<Option<Arc<Session>>>>);
struct Session {
    id:String,
    generation:String,
    label:String,
    master:Mutex<File>,
    child:Mutex<Child>,
    alive:AtomicBool,
    events:Mutex<VecDeque<Value>>,
    seq:Mutex<u64>,
    agent:AgentState,
    command_id:String,
    finished:AtomicBool,
}
impl Session {
    fn info(&self)->Value {let alive=self.alive.load(Ordering::Relaxed);json!({"id":self.id,"cwd":self.label,"ready":alive,"alive":alive,"active":if alive{json!({"id":"ssh","command":"SSH shell"})}else{Value::Null}})}
    fn finish(&self,interrupted:bool,exit_code:Option<i32>){
        if self.finished.swap(true,Ordering::Relaxed){return}
        let _=self.agent.remote_shell_audit(&self.generation,json!({"op":"finish","session_id":self.id,"command_id":self.command_id,"interrupted":interrupted,"exit_code":exit_code,"output":"Interactive SSH shell output was not saved."}));
    }
    fn stop(&self){let was_alive=self.alive.swap(false,Ordering::Relaxed);if let Ok(mut child)=self.child.lock(){if was_alive{let _=child.kill();}let status=child.wait().ok().and_then(|v|v.code());self.finish(was_alive,status);}}
    fn push(&self,kind:&str,data:Value){let mut seq=self.seq.lock().unwrap();*seq+=1;let mut events=self.events.lock().unwrap();events.push_back(json!({"seq":*seq,"kind":kind,"data":data}));while events.len()>512{events.pop_front();}}
}
impl RemoteShellState {
    pub(crate) fn close(&self){if let Ok(mut guard)=self.0.lock(){if let Some(s)=guard.take(){s.stop();}}}
    fn get(&self,id:&str)->Result<Arc<Session>,String>{self.0.lock().map_err(|e|e.to_string())?.as_ref().filter(|s|s.id==id).cloned().ok_or("Remote shell is closed.".into())}
}
fn new_session(generation:String,target:crate::ssh::SshTarget,agent:AgentState)->Result<Arc<Session>,String>{
    target.validate()?;
    let (mut master,mut slave)=(-1,-1);
    if unsafe{libc::openpty(&mut master,&mut slave,std::ptr::null_mut(),std::ptr::null(),std::ptr::null())}<0{return Err(std::io::Error::last_os_error().to_string())}
    let master=unsafe{File::from_raw_fd(master)};let slave=unsafe{File::from_raw_fd(slave)};
    unsafe{libc::fcntl(master.as_raw_fd(),libc::F_SETFL,libc::O_NONBLOCK);}
    let stored_master=master.try_clone().map_err(|e|e.to_string())?;
    let stdin=slave.try_clone().map_err(|e|e.to_string())?;
    let stdout=slave.try_clone().map_err(|e|e.to_string())?;
    let label=target.label();
    static NEXT:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(1);
    let id=format!("remote-shell-{}-{}",std::process::id(),NEXT.fetch_add(1,Ordering::Relaxed));
    let permit=agent.remote_shell_audit(&generation,json!({"op":"begin","session_id":id,"command":"SSH interactive shell"}))?;
    let command_id=permit["command_id"].as_str().ok_or("Remote Agent did not authorize the shell")?.to_owned();
    let mut cmd=Command::new("ssh");cmd.args(target.shell_args())
        .stdin(Stdio::from(stdin))
        .stdout(Stdio::from(stdout))
        .stderr(Stdio::from(slave));
    unsafe{cmd.pre_exec(||{if libc::setsid()<0||libc::ioctl(0,libc::TIOCSCTTY,0)<0{return Err(std::io::Error::last_os_error())}Ok(())});}
    let child=match cmd.spawn(){Ok(child)=>child,Err(e)=>{
        let _=agent.remote_shell_audit(&generation,json!({"op":"finish","session_id":id,"command_id":command_id,"interrupted":true,"exit_code":null,"output":"SSH could not start."}));
        return Err(format!("Could not start remote SSH shell: {e}"))
    }};
    let session=Arc::new(Session{id,generation,label,master:Mutex::new(stored_master),child:Mutex::new(child),alive:AtomicBool::new(true),events:Mutex::new(VecDeque::new()),seq:Mutex::new(0),agent,command_id,finished:AtomicBool::new(false)});
    let reader=session.clone();std::thread::spawn(move||{
        let mut file=master;let mut bytes=[0u8;8192];
        while reader.alive.load(Ordering::Relaxed){
            match file.read(&mut bytes){
                Ok(0)=>break,
                Ok(n)=>reader.push("output",json!(&bytes[..n])),
                Err(e) if e.kind()==std::io::ErrorKind::WouldBlock=>{
                    if reader.child.lock().ok().and_then(|mut c|c.try_wait().ok()).flatten().is_some(){break}
                    std::thread::sleep(Duration::from_millis(20));
                },
                Err(_)=>break,
            }
        }
        let status=reader.child.lock().ok().and_then(|mut c|c.try_wait().ok()).flatten().and_then(|v|v.code());
        reader.alive.store(false,Ordering::Relaxed);reader.finish(false,status);reader.push("exit",json!(null));
    });
    Ok(session)
}
#[tauri::command]
pub async fn remote_shell_open(state:State<'_,RemoteShellState>,agent:State<'_,AgentState>,connection_id:String,owner:Option<String>)->Result<Value,String>{
    if owner.as_deref().unwrap_or("human")!="human" {return Err("AI cannot open an interactive shell.".into());}
    let state=state.inner().clone();let agent=agent.inner().clone();
    tauri::async_runtime::spawn_blocking(move||{
        let _transition=agent.lock_transition()?;
        let target=agent.coding_target(&connection_id)?;
        let mut guard=state.0.lock().map_err(|e|e.to_string())?;
        if guard.as_ref().is_some_and(|s|s.generation!=connection_id||!s.alive.load(Ordering::Relaxed)){if let Some(old)=guard.take(){old.stop();}}
        if guard.is_none(){*guard=Some(new_session(connection_id,target,agent.clone())?)}
        Ok(guard.as_ref().expect("opened").info())
    }).await.map_err(|e|e.to_string())?
}
#[tauri::command]
pub fn remote_shell_input(state:State<'_,RemoteShellState>,session_id:String,data:String)->Result<(),String>{
    if data.len()>8192||data.contains('\0'){return Err("Shell input is too large or contains NUL.".into())}
    let s=state.get(&session_id)?;if !s.alive.load(Ordering::Relaxed){return Err("Remote shell ended.".into())}
    let mut master=s.master.lock().map_err(|e|e.to_string())?;
    master.write_all(data.as_bytes()).map_err(|e|e.to_string())
}
#[tauri::command]
pub fn remote_shell_resize(state:State<'_,RemoteShellState>,session_id:String,cols:u16,rows:u16)->Result<(),String>{
    if cols==0||rows==0||cols>500||rows>200{return Err("Invalid terminal size.".into())}
    let s=state.get(&session_id)?;let fd=s.master.lock().map_err(|e|e.to_string())?.as_raw_fd();
    let size=libc::winsize{ws_row:rows,ws_col:cols,ws_xpixel:0,ws_ypixel:0};
    if unsafe{libc::ioctl(fd,libc::TIOCSWINSZ,&size)}<0{return Err(std::io::Error::last_os_error().to_string())}Ok(())
}
#[tauri::command]
pub fn remote_shell_poll(state:State<'_,RemoteShellState>,session_id:String,after:u64)->Result<Value,String>{
    let s=state.get(&session_id)?;let events=s.events.lock().map_err(|e|e.to_string())?;let mut size=0;
    let items:Vec<_>=events.iter().filter(|e|e["seq"].as_u64().unwrap_or(0)>after).take_while(|e|{size+=e.to_string().len();size<128*1024}).cloned().collect();
    Ok(json!({"session":s.info(),"items":items,"gap":after>0&&events.front().is_some_and(|e|e["seq"].as_u64().unwrap_or(0)>after+1)}))
}
#[tauri::command]
pub fn remote_shell_close(state:State<'_,RemoteShellState>,session_id:String)->Result<(),String>{let _=state.get(&session_id)?;state.close();Ok(())}

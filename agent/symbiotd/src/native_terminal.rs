//! The desktop owns PTYs. The Agent owns permission checks and redacted history.
use serde_json::{json,Value};
use crate::{workspace::{self,Shared},writeapi::{WriteError,WriteState},profiles::Gate};
fn failure(message:impl ToString)->WriteError {WriteError{message:message.to_string(),code:"INVALID_ARGS",step:None}}
pub fn session(st:&mut WriteState,actor:&str,args:&Value,now:&str)->Result<Value,WriteError>{
 if crate::toolapi::actor_kind(actor)!="human" {return Err(WriteError{message:"Only the local human desktop may control a PTY".into(),code:"DENIED_BY_ACTOR",step:None})}
 let op=args["op"].as_str().ok_or_else(||failure("Session operation required"))?;
 if op!="finish" && st.profiles.active().gate_for("shell_exec")==Gate::Denied {return Err(WriteError{message:"The active profile does not permit terminal input".into(),code:"DENIED_BY_PROFILE",step:None})}
 let sid=args["session_id"].as_str().filter(|s|!s.is_empty()&&s.len()<=128).ok_or_else(||failure("Invalid terminal session"))?;
 let result=match op {
  "check"=>{let w=st.workspace.lock().map_err(failure)?;Ok(json!({"cwd":w.terminal_cwd,"allowed":true}))},
  "begin"=>prepare(&st.workspace,&json!({"command":args["command"],"native_session":sid}),actor,false),
  "claim"=>{let mut w=st.workspace.lock().map_err(failure)?;let mut d=w.data.clone();let c=d["commands"].as_array_mut().unwrap().iter_mut().find(|c|c["id"]==args["command_id"]&&c["native_session"]==sid).ok_or_else(||failure("No matching native command approval"))?;
   if c["state"]!="authorized"||c["command_hash"]!=workspace::hash(args["command"].as_str().unwrap_or("")){return Err(failure("Approval was used or does not match this command"))}
   c["state"]=json!("running");c["started"]=json!(now);w.commit(d).map(|_|json!({"command_id":args["command_id"]}))},
  "finish"=>{let mut w=st.workspace.lock().map_err(failure)?;let mut d=w.data.clone();let c=d["commands"].as_array_mut().unwrap().iter_mut().find(|c|c["id"]==args["command_id"]&&c["native_session"]==sid).ok_or_else(||failure("No matching native command"))?;
   if c["state"]!="running" {return Err(failure("The native command is no longer running"))}
   c["state"]=json!(if args["interrupted"].as_bool()==Some(true){"interrupted"}else{"completed"});c["finished"]=json!(now);c["exit_code"]=args["exit_code"].clone();
   let output=args["output"].as_str().unwrap_or("");c["output"]=json!(output.chars().take(32768).collect::<String>());
   if let Some(cwd)=args["cwd"].as_str().filter(|s|s.len()<=4096).and_then(|s|std::path::Path::new(s).canonicalize().ok()).filter(|p|p.is_dir()){w.terminal_cwd=cwd;d["terminal_cwd"]=json!(w.terminal_cwd);}
   w.commit(d).map(|_|json!({"saved":true}))},
  _=>Err("Unknown terminal session operation".into())
 }.map_err(failure)?;
 if op!="check" {st.audit.append(&format!("terminal.native.{op}"),args["command_id"].as_str().unwrap_or(""),actor,now,workspace::clean(&json!({"session_id":sid,"command_id":result["command_id"]})));}
 Ok(result)
}
pub fn prepare(shared:&Shared,args:&Value,actor:&str,approval:bool)->Result<Value,String>{
 let command=args["command"].as_str().filter(|s|!s.trim().is_empty()&&s.len()<=8192&&!s.contains('\0')).ok_or("Command must be 1..8192 bytes without NUL")?;
 let sid=args["native_session"].as_str().filter(|s|!s.is_empty()&&s.len()<=128).ok_or("A native session is required")?;
 let mut w=shared.lock().map_err(|e|e.to_string())?;
 if w.data["commands"].as_array().unwrap().iter().any(|c|c["state"]=="running"||c["state"]=="authorized"){return Err("A terminal command is already active".into())}
 let id=format!("pty-{}",std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos());
 let mut d=w.data.clone();d["commands"].as_array_mut().unwrap().push(workspace::clean(&json!({"id":id,"native_session":sid,"command":command,"command_hash":workspace::hash(command),"cwd":w.terminal_cwd,"actor":actor,"started":crate::normalize::now_rfc3339(),"state":if approval{"authorized"}else{"running"},"output":"","transport":"native-pty"})));
 if d["commands"].as_array().unwrap().len()>100{d["commands"].as_array_mut().unwrap().remove(0);}w.commit(d)?;
 Ok(json!({"applied":true,"command_id":id,"native_session":sid,"state":if approval{"authorized"}else{"running"}}))
}

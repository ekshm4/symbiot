//! Linux PTYs live in the desktop process, never in the privileged capture daemon.
//! Raw input/output is transient; completed blocks go through the Agent's redactor.
use std::{collections::{HashMap,VecDeque},fs::File,io::{Read,Write,Seek,SeekFrom},os::fd::{AsRawFd,FromRawFd},os::unix::process::CommandExt,path::PathBuf,process::{Child,Command,Stdio},sync::{Arc,Mutex,atomic::{AtomicBool,Ordering}},time::{Duration,Instant}};
use serde_json::{json,Value};
use tauri::State;
use crate::agent::AgentState;
#[derive(Default,Clone)] pub struct TerminalState(Arc<Store>);
#[derive(Default)] struct Store(Mutex<HashMap<String,Arc<Session>>>);
impl Drop for Store {fn drop(&mut self){if let Ok(all)=self.0.lock(){for s in all.values(){s.stop();}}}}
struct Session{id:String,master:Mutex<File>,child:Mutex<Child>,pid:i32,stop:AtomicBool,data:Mutex<Data>,agent:AgentState}
struct Data{ready:bool,cwd:String,active:Option<Block>,seq:u64,events:VecDeque<Value>,bytes:usize,exit:Option<i32>,exited:bool}
struct Block{id:String,input:String,output:Vec<u8>,started:Instant,alternate:bool,tail:Vec<u8>}
impl Session{
 fn event(d:&mut Data,mut value:Value){d.seq+=1;value["seq"]=json!(d.seq);d.bytes+=value.to_string().len();d.events.push_back(value);while d.bytes>2*1024*1024||d.events.len()>4096{if let Some(v)=d.events.pop_front(){d.bytes=d.bytes.saturating_sub(v.to_string().len());}else{break}}}
 fn info(&self)->Value{let d=self.data.lock().unwrap();json!({"id":self.id,"shell":"bash","cwd":d.cwd,"ready":d.ready,"alive":!d.exited,"active":d.active.as_ref().map(|b|json!({"id":b.id,"command":b.input})),"owner":"human","sandbox":"none"})}
 fn stop(&self){if self.stop.swap(true,Ordering::Relaxed){return}if let Ok(f)=self.master.lock(){unsafe{let fg=libc::tcgetpgrp(f.as_raw_fd());if fg>0&&fg!=libc::getpgrp(){libc::kill(-fg,libc::SIGHUP);}if self.child.lock().ok().and_then(|mut c|c.try_wait().ok()).flatten().is_none(){libc::kill(-self.pid,libc::SIGHUP);libc::kill(self.pid,libc::SIGKILL);}}}}
 fn output(&self,bytes:Vec<u8>){if bytes.is_empty(){return}let mut d=self.data.lock().unwrap();if let Some(b)=d.active.as_mut(){
  b.tail.extend_from_slice(&bytes);for seq in [b"\x1b[?1049h".as_slice(),b"\x1b[?1047h",b"\x1b[?47h"]{if b.tail.windows(seq.len()).any(|w|w==seq){b.alternate=true;}}
  if b.tail.len()>32{b.tail=b.tail[b.tail.len()-32..].to_vec();}let take=(32768usize.saturating_sub(b.output.len())).min(bytes.len());b.output.extend_from_slice(&bytes[..take]);
 }Self::event(&mut d,json!({"kind":"output","data":bytes}));}
 fn finish(&self,code:Option<i32>,cwd:Option<String>,interrupted:bool){
  let (block,cwd)={let mut d=self.data.lock().unwrap();if let Some(p)=cwd.and_then(|s|PathBuf::from(s).canonicalize().ok()).filter(|p|p.is_dir()){d.cwd=p.to_string_lossy().into_owned();}d.ready=!interrupted; (d.active.take(),d.cwd.clone())};
  if let Some(b)=block {let output=if b.alternate{"[Interactive screen closed. Screen contents were not saved.]".to_owned()}else{String::from_utf8_lossy(&b.output).into_owned()};
   let saved=self.agent.terminal_rpc(json!({"op":"finish","session_id":self.id,"command_id":b.id,"exit_code":code,"cwd":cwd,"output":output,"interrupted":interrupted}));
   let mut d=self.data.lock().unwrap();Self::event(&mut d,json!({"kind":"end","block_id":b.id,"exit_code":code,"duration_ms":b.started.elapsed().as_millis() as u64,"error":saved.err()}));
  }
 }
 fn write(&self,bytes:&[u8])->Result<(),String>{let mut file=self.master.lock().map_err(|e|e.to_string())?;let start=Instant::now();let mut rest=bytes;while !rest.is_empty(){match file.write(rest){Ok(0)=>return Err("Terminal input closed".into()),Ok(n)=>rest=&rest[n..],Err(e)if e.kind()==std::io::ErrorKind::WouldBlock&&start.elapsed()<Duration::from_secs(1)=>std::thread::sleep(Duration::from_millis(2)),Err(e)=>return Err(e.to_string())}}Ok(())}
}
fn random_id()->Result<String,String>{let mut bytes=[0u8;16];File::open("/dev/urandom").and_then(|mut f|f.read_exact(&mut bytes)).map_err(|e|e.to_string())?;Ok(bytes.iter().map(|b|format!("{b:02x}")).collect())}
fn resize_fd(fd:i32,cols:u16,rows:u16)->Result<(),String>{if !(10..=500).contains(&cols)||!(2..=300).contains(&rows){return Err("Invalid terminal dimensions".into())}let size=libc::winsize{ws_row:rows,ws_col:cols,ws_xpixel:0,ws_ypixel:0};if unsafe{libc::ioctl(fd,libc::TIOCSWINSZ,&size)}<0{Err(std::io::Error::last_os_error().to_string())}else{Ok(())}}
struct Parser{pending:Vec<u8>,prefix:Vec<u8>}
enum Piece{Output(Vec<u8>),Prompt(i32,String)}
impl Parser{
 fn push(&mut self,bytes:&[u8])->Vec<Piece>{self.pending.extend_from_slice(bytes);let mut out=Vec::new();loop{
  if let Some(start)=self.pending.windows(self.prefix.len()).position(|w|w==self.prefix){
   if start>0{out.push(Piece::Output(self.pending.drain(..start).collect()));}
   if let Some(end)=self.pending.iter().position(|b|*b==7){let marker=self.pending.drain(..=end).collect::<Vec<_>>();let body=String::from_utf8_lossy(&marker[self.prefix.len()..marker.len()-1]);if let Some((code,cwd))=body.split_once(';'){if let Ok(code)=code.parse(){out.push(Piece::Prompt(code,cwd.to_owned()));}}continue;}
   if self.pending.len()>8192{out.push(Piece::Output(self.pending.drain(..).collect()));}break;
  }
  let keep=(1..self.prefix.len()).rev().find(|n|self.pending.ends_with(&self.prefix[..*n])).unwrap_or(0);
  let n=self.pending.len()-keep;if n>0{out.push(Piece::Output(self.pending.drain(..n).collect()));}break;
 }out}
}
fn shell_init(nonce:&str)->Result<File,String>{
 let name=std::ffi::CString::new("symbiot-shell-init").unwrap();
 let fd=unsafe{libc::memfd_create(name.as_ptr(),libc::MFD_CLOEXEC)};
 if fd<0{return Err(std::io::Error::last_os_error().to_string())}
 let mut file=unsafe{File::from_raw_fd(fd)};
 // Load the user's normal interactive configuration before installing our
 // block markers. The integration file stays in memory, never in ~/.bashrc.
 let script=format!(r#"
if [[ -r "$HOME/.bashrc" ]]; then builtin source "$HOME/.bashrc"; fi
HISTFILE=/dev/null; HISTSIZE=0; HISTFILESIZE=0
__symbiot_hooks=("${{PROMPT_COMMAND[@]}}")
__symbiot_emit() {{
 builtin printf '\033]777;symbiot;{nonce};%s;%s\007' "$__symbiot_status" "$PWD"
 PS1=; PS2=
}}
PROMPT_COMMAND=('__symbiot_status=$?' "${{__symbiot_hooks[@]}}" __symbiot_emit)
PS1=; PS2=
exec 3<&-
"#);
 file.write_all(script.as_bytes()).and_then(|_|file.seek(SeekFrom::Start(0)).map(|_|())).map_err(|e|e.to_string())?;
 Ok(file)
}
fn open(agent:AgentState,cwd:Option<String>)->Result<Arc<Session>,String>{open_with(agent,cwd,&[])}
fn open_with(agent:AgentState,cwd:Option<String>,environment:&[(String,String)])->Result<Arc<Session>,String>{
 if unsafe{libc::geteuid()}==0{return Err("The desktop terminal must run as your ordinary OS user".into())}
 let agent=agent.pin_local()?;
 let id=random_id()?;let check=agent.terminal_rpc(json!({"op":"check","session_id":id}))?;
 let cwd=match cwd{Some(p)=>PathBuf::from(p).canonicalize().map_err(|e|e.to_string())?,None=>check["cwd"].as_str().and_then(|p|PathBuf::from(p).canonicalize().ok()).filter(|p|p.is_dir()).or_else(||std::env::current_dir().ok()).ok_or("No terminal directory is available")?};
 if !cwd.is_dir(){return Err("Terminal directory does not exist".into())}
 let(mut master,mut slave)=(-1,-1);if unsafe{libc::openpty(&mut master,&mut slave,std::ptr::null_mut(),std::ptr::null(),std::ptr::null())}<0{return Err(std::io::Error::last_os_error().to_string())}
 let master=unsafe{File::from_raw_fd(master)};let slave=unsafe{File::from_raw_fd(slave)};
 unsafe{libc::fcntl(master.as_raw_fd(),libc::F_SETFD,libc::FD_CLOEXEC);libc::fcntl(master.as_raw_fd(),libc::F_SETFL,libc::O_NONBLOCK);}
 resize_fd(master.as_raw_fd(),100,30)?;
 let nonce=random_id()?;let prefix=format!("\x1b]777;symbiot;{nonce};");
 // Only the private marker establishes a block boundary. Program output is never evaluated.
 let init=shell_init(&nonce)?;let init_fd=init.as_raw_fd();
 let mut cmd=Command::new("/bin/bash");cmd.args(["--noprofile","--rcfile","/proc/self/fd/3","--noediting","-i"]).current_dir(&cwd).env("TERM","xterm-256color").env("COLORTERM","truecolor").env("HISTFILE","/dev/null").env("HISTSIZE","0").env("HISTFILESIZE","0").env("PS1","").env("PS2","").envs(environment.iter().map(|(k,v)|(k,v))).stdin(Stdio::from(slave.try_clone().map_err(|e|e.to_string())?)).stdout(Stdio::from(slave.try_clone().map_err(|e|e.to_string())?)).stderr(Stdio::from(slave));
 unsafe{cmd.pre_exec(move||{if (init_fd!=3&&libc::dup2(init_fd,3)<0)||libc::fcntl(3,libc::F_SETFD,0)<0{return Err(std::io::Error::last_os_error())}if libc::setsid()<0||libc::ioctl(0,libc::TIOCSCTTY,0)<0{return Err(std::io::Error::last_os_error())}libc::prctl(libc::PR_SET_PDEATHSIG,libc::SIGHUP);Ok(())});}
 let child=cmd.spawn().map_err(|e|e.to_string())?;let pid=child.id() as i32;let mut read=master.try_clone().map_err(|e|e.to_string())?;
 let session=Arc::new(Session{id,master:Mutex::new(master),child:Mutex::new(child),pid,stop:AtomicBool::new(false),agent,data:Mutex::new(Data{ready:false,cwd:cwd.to_string_lossy().into_owned(),active:None,seq:0,events:VecDeque::new(),bytes:0,exit:None,exited:false})});
 let s=session.clone();std::thread::spawn(move||{let mut parser=Parser{pending:Vec::new(),prefix:prefix.into_bytes()};let mut bytes=[0u8;8192];let mut status=None;loop{
  if s.stop.load(Ordering::Relaxed){break}
  match read.read(&mut bytes){Ok(0)=>break,Ok(n)=>for piece in parser.push(&bytes[..n]){match piece{Piece::Output(b)=>s.output(b),Piece::Prompt(code,cwd)=>s.finish(Some(code),Some(cwd),false)}},Err(e)if e.kind()==std::io::ErrorKind::WouldBlock=>{if let Ok(Some(exit))=s.child.lock().unwrap().try_wait(){status=exit.code();break;}std::thread::sleep(Duration::from_millis(8));},Err(_)=>break}
 }let interrupted=s.stop.load(Ordering::Relaxed);s.stop();let status=s.child.lock().unwrap().wait().ok().and_then(|s|s.code()).or(status);s.finish(status,None,interrupted||status.is_none());let mut d=s.data.lock().unwrap();d.exit=status;d.exited=true;Session::event(&mut d,json!({"kind":"exit","code":status}));});
 Ok(session)
}
fn get(state:&TerminalState,id:&str)->Result<Arc<Session>,String>{state.0.0.lock().map_err(|e|e.to_string())?.get(id).cloned().ok_or_else(||"Terminal session no longer exists".into())}
#[tauri::command] pub async fn term_open(state:State<'_,TerminalState>,agent:State<'_,AgentState>,cwd:Option<String>,owner:Option<String>)->Result<Value,String>{
 if owner.as_deref().unwrap_or("human")!="human"{return Err("AI must propose a command and obtain human approval".into())}
 let state=state.inner().clone();let agent=agent.inner().clone();tauri::async_runtime::spawn_blocking(move||{let _transition=agent.lock_transition()?;let mut all=state.0.0.lock().map_err(|e|e.to_string())?;if let Some(s)=all.values().find(|s|!s.stop.load(Ordering::Relaxed)){return Ok(s.info())}all.clear();let s=open(agent.clone(),cwd)?;let info=s.info();all.insert(s.id.clone(),s);Ok(info)}).await.map_err(|e|e.to_string())?
}
#[tauri::command] pub async fn term_run(state:State<'_,TerminalState>,session_id:String,input:String,approval:Option<String>)->Result<Value,String>{
 let s=get(&state,&session_id)?;tauri::async_runtime::spawn_blocking(move||run_session(s,input,approval)).await.map_err(|e|e.to_string())?
}
fn run_session(s:Arc<Session>,input:String,approval:Option<String>)->Result<Value,String>{
  let _transition=s.agent.lock_transition()?;
  if input.trim().is_empty()||input.len()>8192||input.contains('\0'){return Err("Command must be 1..8192 bytes without NUL".into())}
  let mut d=s.data.lock().map_err(|e|e.to_string())?;if !d.ready||d.active.is_some()||s.stop.load(Ordering::Relaxed){return Err("The terminal is busy or has exited".into())}
  let permit=if let Some(id)=approval{s.agent.terminal_rpc(json!({"op":"claim","session_id":s.id,"command_id":id,"command":input}))?}else{s.agent.terminal_rpc(json!({"op":"begin","session_id":s.id,"command":input}))?};
  let id=permit["command_id"].as_str().ok_or("Agent did not authorize the command")?.to_owned();d.active=Some(Block{id:id.clone(),input:input.clone(),output:Vec::new(),started:Instant::now(),alternate:false,tail:Vec::new()});d.ready=false;drop(d);
  // Suppress the transport wrapper echo. The first shell operation restores
  // normal tty echo for read, ssh, sudo, and every other interactive program.
  {let f=s.master.lock().unwrap();let mut term=std::mem::MaybeUninit::<libc::termios>::uninit();if unsafe{libc::tcgetattr(f.as_raw_fd(),term.as_mut_ptr())}==0{let mut term=unsafe{term.assume_init()};term.c_lflag&=!(libc::ECHO|libc::ECHONL);unsafe{libc::tcsetattr(f.as_raw_fd(),libc::TCSANOW,&term);}}}
  let wrapper=format!("stty echo; eval -- '{}'\n",input.replace('\'',"'\\''"));if let Err(e)=s.write(wrapper.as_bytes()){s.finish(None,None,true);return Err(e)}Ok(json!({"command_id":id}))
}
#[tauri::command] pub async fn term_input(state:State<'_,TerminalState>,session_id:String,data:String)->Result<(),String>{let s=get(&state,&session_id)?;tauri::async_runtime::spawn_blocking(move||{if data.len()>8192{return Err("Paste in chunks smaller than 8192 bytes".into())}if s.data.lock().unwrap().active.is_none(){return Err("Use the command input to start a command".into())}s.agent.terminal_rpc(json!({"op":"check","session_id":s.id}))?;s.write(data.as_bytes())}).await.map_err(|e|e.to_string())?}
#[tauri::command] pub fn term_resize(state:State<'_,TerminalState>,session_id:String,cols:u16,rows:u16)->Result<(),String>{let s=get(&state,&session_id)?;let f=s.master.lock().map_err(|e|e.to_string())?;resize_fd(f.as_raw_fd(),cols,rows)}
#[tauri::command] pub fn term_poll(state:State<'_,TerminalState>,session_id:String,after:u64)->Result<Value,String>{let s=get(&state,&session_id)?;let info=s.info();let d=s.data.lock().unwrap();let mut size=0;let items:Vec<_>=d.events.iter().filter(|e|e["seq"].as_u64().unwrap()>after).take_while(|e|{size+=e.to_string().len();size<128*1024}).cloned().collect();Ok(json!({"session":info,"items":items,"gap":after>0&&d.events.front().is_some_and(|e|e["seq"].as_u64().unwrap()>after+1)}))}
#[tauri::command] pub fn term_close(state:State<'_,TerminalState>,session_id:String)->Result<(),String>{let s=get(&state,&session_id)?;s.stop();Ok(())}
#[cfg(test)] mod tests{
 #[test] #[ignore="requires the private GPT Agent; run explicitly with SYMBIOT_SOCKET"]
 fn real_pty_editing_monitoring_input_resize_and_shell_state(){
  let socket=std::env::var("SYMBIOT_SOCKET").unwrap();let agent=AgentState::terminal_test_connect(&socket);let dir=std::env::temp_dir().join(format!("symbiot-pty-{}",std::process::id()));std::fs::create_dir_all(&dir).unwrap();let baseline=dir.join("baseline-home");std::fs::create_dir_all(&baseline).unwrap();let s=open_with(agent,None,&[("HOME".into(),baseline.to_string_lossy().into_owned())]).unwrap();let initial=std::env::current_dir().unwrap().to_string_lossy().into_owned();
  fn wait(s:&Session,done:bool){let start=Instant::now();loop{let d=s.data.lock().unwrap();let ok=if done{d.ready&&d.active.is_none()}else{d.active.as_ref().is_some_and(|b|b.alternate)};drop(d);if ok{return}assert!(start.elapsed()<Duration::from_secs(35),"PTY did not reach expected state: {}",s.info());std::thread::sleep(Duration::from_millis(20));}}
  fn run(s:&Arc<Session>,command:&str){wait(s,true);run_session(s.clone(),command.into(),None).unwrap();}
  fn output(s:&Session)->String{s.data.lock().unwrap().events.iter().filter_map(|e|if e["kind"]=="output"{Some(e["data"].as_array().unwrap().iter().map(|v|v.as_u64().unwrap()as u8).collect::<Vec<_>>())}else{None}).map(|b|String::from_utf8_lossy(&b).into_owned()).collect()}
  struct Cleanup(Arc<Session>);impl Drop for Cleanup{fn drop(&mut self){self.0.stop();}}let _cleanup=Cleanup(s.clone());
  let file=dir.join("editor.txt");
  run(&s,&format!("nvim --clean -i NONE '{}'",file.display()));wait(&s,false);resize_fd(s.master.lock().unwrap().as_raw_fd(),93,27).unwrap();s.write(b"iPTY editor input works\x1b:wq\r").unwrap();wait(&s,true);assert_eq!(std::fs::read_to_string(&file).unwrap(),"PTY editor input works\n");
  run(&s,"top");let start=Instant::now();loop{if output(&s).contains("Tasks:"){break}assert!(start.elapsed()<Duration::from_secs(5),"top did not draw");std::thread::sleep(Duration::from_millis(20));}s.write(b"q").unwrap();wait(&s,true);
  run(&s,"less /etc/services");wait(&s,false);s.write(b"q").unwrap();wait(&s,true);
  run(&s,"read -r -p 'input-check: ' answer; printf 'read-result:%s\\n' \"$answer\"");std::thread::sleep(Duration::from_millis(100));s.write(b"typed into program\r").unwrap();wait(&s,true);assert!(output(&s).contains("read-result:typed into program"));
  run(&s,&format!("cd '{}'; export SYMBIOT_PTY_TEST=persistent",dir.display()));wait(&s,true);run(&s,"printf 'state:%s:%s\\n' \"$PWD\" \"$SYMBIOT_PTY_TEST\"; stty size");wait(&s,true);let out=output(&s);assert!(out.contains(&format!("state:{}:persistent",dir.display())));assert!(out.contains("27 93"));
  run(&s,"sleep 21; printf survived-old-timeout");wait(&s,true);assert!(output(&s).contains("survived-old-timeout"));
  run(&s,"sleep 60");std::thread::sleep(Duration::from_millis(100));s.write(b"\x03").unwrap();wait(&s,true);
  run(&s,"printf 'shell-after-interrupt\\n'");wait(&s,true);assert!(output(&s).contains("shell-after-interrupt"));
  run(&s,&format!("cd '{}'",initial));wait(&s,true);
  s.stop();let closing=Instant::now();while s.info()["alive"]==true&&closing.elapsed()<Duration::from_secs(5){std::thread::sleep(Duration::from_millis(20));}assert!(!s.info()["alive"].as_bool().unwrap());
  // A separate HOME/XDG fixture proves normal startup, aliases, and a real
  // installed Neovim's config/theme without touching the user's editor files.
  let home=dir.join("home");let config=dir.join("config");let app="symbiot-pty-theme-test";std::fs::create_dir_all(&home).unwrap();std::fs::create_dir_all(config.join(app)).unwrap();
  std::fs::write(home.join(".bashrc"),"export SYMBIOT_RC_TEST=from_bashrc\nalias symbiot_nvim_test='nvim'\nPROMPT_COMMAND=('SYMBIOT_PROMPT_HOOK=loaded')\n").unwrap();
  let marker=dir.join("nvim-theme.json");let themed=dir.join("themed.txt");
  let lua=r#"vim.opt.termguicolors = true
vim.cmd.colorscheme('habamax')
vim.api.nvim_set_hl(0, 'Normal', {fg=0xddeeff, bg=0x142536})
vim.api.nvim_create_autocmd('VimEnter', {once=true, callback=function()
 vim.fn.writefile({vim.json.encode({scheme=vim.g.colors_name, background=vim.api.nvim_get_hl(0,{name='Normal'}).bg, rgb=vim.o.termguicolors, config=vim.fn.stdpath('config'), executable=vim.v.progpath, resolved=vim.fn.exepath('nvim')})}, __MARKER__)
end})
"#.replace("__MARKER__",&json!(marker.to_string_lossy()).to_string());
  std::fs::write(config.join(app).join("init.lua"),lua).unwrap();
  let env=vec![("HOME".into(),home.to_string_lossy().into_owned()),("XDG_CONFIG_HOME".into(),config.to_string_lossy().into_owned()),("XDG_DATA_HOME".into(),dir.join("data").to_string_lossy().into_owned()),("XDG_STATE_HOME".into(),dir.join("state").to_string_lossy().into_owned()),("XDG_CACHE_HOME".into(),dir.join("cache").to_string_lossy().into_owned()),("NVIM_APPNAME".into(),app.into())];
  let configured=open_with(AgentState::terminal_test_connect(&socket),Some(initial.clone()),&env).unwrap();let _configured_cleanup=Cleanup(configured.clone());
  run(&configured,"printf 'rc:%s hook:%s\\n' \"$SYMBIOT_RC_TEST\" \"$SYMBIOT_PROMPT_HOOK\"; type -t symbiot_nvim_test");wait(&configured,true);let out=output(&configured);assert!(out.contains("rc:from_bashrc hook:loaded"));assert!(out.contains("alias"));
  run(&configured,"false");wait(&configured,true);let start=Instant::now();loop{let last=configured.data.lock().unwrap().events.iter().rev().find(|e|e["kind"]=="end").cloned();if last.as_ref().is_some_and(|e|e["exit_code"]==1){break}assert!(start.elapsed()<Duration::from_secs(5),"Prompt hooks must preserve the command exit status");std::thread::sleep(Duration::from_millis(20));}
  run(&configured,&format!("symbiot_nvim_test '{}'",themed.display()));wait(&configured,false);let start=Instant::now();while !marker.exists(){assert!(start.elapsed()<Duration::from_secs(10),"Neovim did not load the normal configuration");std::thread::sleep(Duration::from_millis(20));}
  let info:Value=serde_json::from_str(&std::fs::read_to_string(&marker).unwrap()).unwrap();assert_eq!(info["scheme"],"habamax");assert_eq!(info["background"],0x142536);assert_eq!(info["rgb"],true);assert_eq!(info["config"],json!(config.join(app)));assert_eq!(std::fs::canonicalize(info["executable"].as_str().unwrap()).unwrap(),std::fs::canonicalize(info["resolved"].as_str().unwrap()).unwrap());
  configured.write(b"iConfigured theme works\x1b:wq\r").unwrap();wait(&configured,true);assert_eq!(std::fs::read_to_string(&themed).unwrap(),"Configured theme works\n");assert!(output(&configured).contains("48;2;20;37;54"));
  run(&configured,&format!("cd '{}'",initial));wait(&configured,true);configured.stop();let closing=Instant::now();while configured.info()["alive"]==true&&closing.elapsed()<Duration::from_secs(5){std::thread::sleep(Duration::from_millis(20));}assert!(!configured.info()["alive"].as_bool().unwrap());

  // A command start racing a machine switch has exactly one winner. The
  // losing path cannot launch into a terminal whose Agent was just detached.
  for _ in 0..4 {
   let owner=AgentState::terminal_test_connect(&socket);
   let raced=open_with(owner.clone(),Some(initial.clone()),&env).unwrap();let _race_cleanup=Cleanup(raced.clone());wait(&raced,true);
   let terminals=TerminalState::default();terminals.0.0.lock().unwrap().insert(raced.id.clone(),raced.clone());
   let barrier=Arc::new(std::sync::Barrier::new(2));let start=barrier.clone();let command_session=raced.clone();
   let command=std::thread::spawn(move||{start.wait();run_session(command_session,"sleep 60".into(),None)});
   let switching=std::thread::spawn(move||{barrier.wait();let _transition=owner.lock_transition().unwrap();terminals.prepare_agent_switch()});
   let command=command.join().unwrap();let switching=switching.join().unwrap();
   assert_ne!(command.is_ok(),switching.is_ok(),"one of command start / machine switch must refuse: command={command:?}, switch={switching:?}");
   raced.stop();let closing=Instant::now();while raced.info()["alive"]==true&&closing.elapsed()<Duration::from_secs(5){std::thread::sleep(Duration::from_millis(20));}assert_eq!(raced.info()["alive"],false);
  }
  println!("PTY acceptance: installed editor/theme, monitor, pager, prompt, resize, persistent shell, interrupt and command/switch races passed");
  std::fs::remove_dir_all(dir).unwrap();
 }

 use super::*;
 #[test] fn private_markers_survive_split_reads_without_eating_program_output(){let mut p=Parser{pending:Vec::new(),prefix:b"\x1b]777;symbiot;nonce;".to_vec()};let mut pieces=p.push(b"hello\x1b]777;sym");pieces.extend(p.push(b"biot;nonce;7;/a path\x07world"));assert!(matches!(&pieces[0],Piece::Output(b)if b==b"hello"));assert!(matches!(&pieces[1],Piece::Prompt(7,c)if c=="/a path"));assert!(matches!(&pieces[2],Piece::Output(b)if b==b"world"));}
 #[test] fn terminal_size_is_bounded(){assert!(resize_fd(-1,0,10).is_err());assert!(resize_fd(-1,100,0).is_err());}
}

impl TerminalState{
 pub(crate) fn prepare_agent_switch(&self)->Result<(),String>{
  let mut sessions=self.0.0.lock().map_err(|e|e.to_string())?;
  if sessions.values().any(|s|s.data.lock().map(|d|d.active.is_some()).unwrap_or(true)){return Err("A terminal command is running. Finish it or close the session before changing machines.".into())}
  for session in sessions.values(){session.stop();}sessions.clear();Ok(())
 }
}

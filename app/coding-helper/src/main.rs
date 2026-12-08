//! An unprivileged coding workspace over a verified SSH stdio session.
//! No listener, root privileges, shell evaluation or Agent socket access.
use std::io::{self, BufRead, Read, Write};
use std::path::PathBuf;
use serde_json::{json, Value};
use symbiot_coding_core::{coding::{apply, checkpoint, exec, tools, types::{ChangeSet, FileEdit}}, sandbox, workspace::Workspace};

const MAX_REQUEST: u64 = 4 * 1024 * 1024;
const MAX_RESPONSE: usize = 4 * 1024 * 1024;

struct Open {
    id: String,
    ws: Workspace,
    store: PathBuf,
    changes: Vec<ChangeSet>,
    next: u64,
}

fn arg<'a>(args: &'a Value, key: &str) -> Result<&'a str, String> {
    args.get(key).and_then(Value::as_str).ok_or_else(|| format!("{key} must be text"))
}

fn open(path: &str) -> Result<(Open, Value), String> {
    if !std::path::Path::new(path).is_absolute() {return Err("Enter a full project folder path on the remote machine.".into());}
    let root = PathBuf::from(path).canonicalize().map_err(|e| format!("{path}: {e}"))?;
    if !root.is_dir() { return Err("Choose a project folder, not a file.".into()); }
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    if root == home || root == PathBuf::from("/") {
        return Err("Open a project folder, not the home directory or filesystem root.".into());
    }
    let id = format!("ws-{}", &checkpoint::sha256_of(root.to_string_lossy().as_bytes())[..16]);
    let name = root.file_name().map(|v| v.to_string_lossy().to_string()).unwrap_or_else(|| id.clone());
    let is_git = root.join(".git").exists();
    let (sandbox_ready, sandbox_note) = match sandbox::usable() { Ok(()) => (true, String::new()), Err(e) => (false, e) };
    let info = json!({"id":id,"root":root,"name":name,"isGit":is_git,"sandboxReady":sandbox_ready,"sandboxNote":sandbox_note});
    let store = checkpoint::default_store()?;
    Ok((Open {id, ws: Workspace::new(root), store, changes:Vec::new(), next:1}, info))
}

fn now() -> String {
    format!("@{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|v|v.as_secs()).unwrap_or(0))
}

fn dispatch(state: &mut Option<Open>, request: &Value) -> Result<Value, String> {
    if request.get("version").and_then(Value::as_u64) != Some(1) { return Err("Unsupported coding protocol version.".into()); }
    let op = arg(request, "op")?;
    let args = request.get("args").filter(|v|v.is_object()).ok_or("args must be an object")?;
    if op == "open" {
        let (workspace, info) = open(arg(args,"path")?)?;
        *state = Some(workspace);
        return Ok(info);
    }
    if op == "hello" { return Ok(json!({"version":1,"helper":"symbiot-coding-helper"})); }
    let o = state.as_mut().ok_or("Open a coding workspace first.")?;
    match op {
        "read_file" => Ok(json!(tools::read_file(&o.ws, arg(args,"path")?)?)),
        "search" => Ok(json!(tools::search(&o.ws, arg(args,"needle")?)?.into_iter().map(|m|json!({"path":m.path,"line":m.line,"text":m.text})).collect::<Vec<_>>())),
        "list_dir" => Ok(json!(tools::list_dir(&o.ws, args.get("path").and_then(Value::as_str).unwrap_or("."))?)),
        "git_status" => Ok(json!(tools::git_status(&o.ws)?)),
        "git_diff" => {
            let paths: Vec<String> = serde_json::from_value(args.get("paths").cloned().unwrap_or_else(||json!([]))).map_err(|e|e.to_string())?;
            Ok(json!(tools::git_diff(&o.ws, &paths)?))
        },
        "test_command" => Ok(json!(exec::test_command(&o.ws)?)),
        "run_command" => {
            if args.get("host") == Some(&json!(true)) { return Err("Remote coding commands cannot run outside the sandbox.".into()); }
            Ok(json!(exec::run_command(&o.ws,arg(args,"command")?,false,false,exec::DEFAULT_TIMEOUT)))
        },
        "run_tests" => {
            let cmd=exec::test_command(&o.ws)?;
            Ok(json!(exec::run_command(&o.ws,&cmd,false,false,exec::DEFAULT_TIMEOUT)))
        },
        "propose" => {
            let edits:Vec<FileEdit>=serde_json::from_value(args.get("edits").cloned().ok_or("edits required")?).map_err(|e|e.to_string())?;
            let id=format!("cs-{}",o.next);
            let cs=tools::propose_edit(&o.ws,&id,arg(args,"taskId")?,edits)?;
            o.next+=1;o.changes.push(cs.clone());Ok(json!(cs))
        },
        "apply" | "undo" | "undo_warning" => {
            let id=arg(args,"changeSetId")?;
            let cs=o.changes.iter_mut().find(|c|c.id==id).ok_or_else(||format!("Unknown change set {id}"))?;
            match op {
                "apply" => { let paths=apply::apply(&o.store,&o.ws,&o.id,cs,&format!("{id}-before"),&now())?;
                    Ok(json!({"applied":paths,"checkpoint":cs.checkpoint_id,"state":cs.state})) },
                "undo" => {let paths=apply::undo(&o.store,&o.ws,&o.id,cs)?;Ok(json!({"restored":paths,"state":cs.state}))},
                _ => Ok(json!(apply::warn_changed_since(&o.store,&o.ws,&o.id,cs)?)),
            }
        },
        _ => Err(format!("Unknown coding operation {op}")),
    }
}

fn main() {
    if std::env::args().skip(1).collect::<Vec<_>>() != ["--stdio"] {
        eprintln!("Usage: symbiot-coding-helper --stdio");
        std::process::exit(2);
    }
    if unsafe { libc_geteuid() } == 0 { eprintln!("Coding helper refuses root.");std::process::exit(2); }
    let mut state=None;
    let stdin=io::stdin();let mut input=stdin.lock();let mut output=io::stdout().lock();
    loop {
        let mut bytes=Vec::new();
        let read=(&mut input).take(MAX_REQUEST+1).read_until(b'\n',&mut bytes);
        let Ok(n)=read else {break};if n==0 {break}
        let result=if n as u64>MAX_REQUEST || !bytes.ends_with(b"\n") {
            Err("Coding request is too large or incomplete.".to_string())
        } else {
            serde_json::from_slice::<Value>(&bytes).map_err(|e|e.to_string()).and_then(|v|dispatch(&mut state,&v))
        };
        let response=match result {Ok(v)=>json!({"ok":true,"value":v}),Err(e)=>json!({"ok":false,"error":e})};
        let mut line=response.to_string();
        if line.len()>MAX_RESPONSE {line=json!({"ok":false,"error":"Coding response exceeded 4 MiB; narrow the request."}).to_string();}
        if writeln!(output,"{line}").and_then(|_|output.flush()).is_err(){break}
    }
}

#[cfg(unix)] unsafe fn libc_geteuid() -> u32 { extern "C" { fn geteuid() -> u32; } geteuid() }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn remote_workspace_never_reads_secrets_or_writes_before_apply() {
        let root=std::env::temp_dir().join(format!("symbiot-coding-helper-test-{}",std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("safe.txt"),"old\n").unwrap();
        std::fs::write(root.join(".env"),"SECRET=hidden\n").unwrap();
        let mut state=None;
        assert!(dispatch(&mut state,&json!({"version":1,"op":"open","args":{"path":root}})).is_ok());
        assert_eq!(dispatch(&mut state,&json!({"version":1,"op":"read_file","args":{"path":"safe.txt"}})).unwrap(),"old\n");
        assert!(dispatch(&mut state,&json!({"version":1,"op":"read_file","args":{"path":".env"}})).is_err());
        assert!(dispatch(&mut state,&json!({"version":1,"op":"propose","args":{"taskId":"t","edits":[{"path":"new.txt","kind":"create","content":"new","explanation":"Add a file"}]}})).is_ok());
        assert!(!root.join("new.txt").exists());
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn remote_workspace_requires_an_explicit_absolute_path() {
        assert!(open(".").is_err());
        assert!(open("/").is_err());
    }
}

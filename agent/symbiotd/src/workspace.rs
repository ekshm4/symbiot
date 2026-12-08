//! Persisted services for the supplied desktop screens. All mutations enter
//! through the existing action planner; this module never grants consent.
use crate::store::EventStore;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
pub type Shared = Arc<Mutex<Workspace>>;
pub struct Workspace {
    pub data: Value,
    pub store: Option<Arc<Mutex<EventStore>>>,
    pub root: PathBuf,
    /// Terminal location is separate from the checkpoint workspace boundary.
    pub terminal_cwd: PathBuf,
    pub proxy: Option<crate::traffic::Proxy>,
    pub training: Option<TrainingJob>,
    pub rule_baseline: std::collections::HashMap<String, bool>,
}
pub fn defaults() -> Value {
    json!({"schema":1,"policies":[
 {"id":"tracking","title":"Remove tracking headers","description":"Remove Referer, X-Client-Data and X-Device-ID from HTTP proxy requests.","enabled":true,"headers":["referer","x-client-data","x-device-id"]},
 {"id":"agent","title":"Minimize User-Agent","description":"Replace the HTTP User-Agent with Symbiot/1.","enabled":true,"headers":["user-agent"],"replacement":"Symbiot/1"},
 {"id":"cookies","title":"Remove cookies","description":"Remove Cookie headers from HTTP proxy requests. Can sign you out.","enabled":false,"headers":["cookie"]}],"rule_overrides":{},"labels":{},"models":[],"active_model":null,"checkpoints":[],"commands":[],"requests":[],"canvas":{"nodes":[],"edges":[]}})
}
impl Default for Workspace {
    fn default() -> Self {
        Self {
            data: defaults(),
            store: None,
            root: std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/tmp")),
            terminal_cwd: std::env::current_dir().unwrap_or_else(|_|PathBuf::from("/tmp")),
            proxy: None,
            training: None,
            rule_baseline: Default::default(),
        }
    }
}
pub fn clean(v: &Value) -> Value {
    match v {
        Value::String(s) => {
            let text = crate::redact::redact_str("workspace", s).0;
            static BEARER: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
            let bearer = BEARER.get_or_init(|| {
                regex::Regex::new(r"(?i)(bearer|basic) +[A-Za-z0-9+/_=.-]+").expect("static regex")
            });
            let text = bearer
                .replace_all(&text, format!("$1 {}", crate::redact::MASK))
                .into_owned();
            json!(text
                .split('\n')
                .map(|line| {
                    if let Some((k, _)) = line.split_once(':') {
                        if crate::redact::header_is_secret(k.trim()) {
                            return format!("{k}: {}", crate::redact::MASK);
                        }
                    }
                    line.to_owned()
                })
                .collect::<Vec<_>>()
                .join("\n"))
        }
        Value::Array(a) => Value::Array(a.iter().map(clean).collect()),
        Value::Object(o) => Value::Object(
            o.iter()
                .map(|(k, v)| {
                    let value = if crate::redact::header_is_secret(k) {
                        json!(crate::redact::MASK)
                    } else {
                        clean(v)
                    };
                    (k.clone(), value)
                })
                .collect(),
        ),
        v => v.clone(),
    }
}
fn error(s: impl ToString) -> String {
    s.to_string()
}
pub fn hash(s: &str) -> String {
    format!("{:x}", Sha256::digest(s.as_bytes()))
}
pub fn config(data: &Value) -> Value {
    json!({"policies":data["policies"],"rule_overrides":data["rule_overrides"],"canvas":data["canvas"]})
}
impl Workspace {
    pub fn open(store: Arc<Mutex<EventStore>>, root: PathBuf) -> Result<Self, String> {
        let mut data = defaults();
        if let Some(saved) = store
            .lock()
            .map_err(error)?
            .module("desktop")
            .get("state")
            .map_err(error)?
        {
            for (k, v) in saved.as_object().ok_or("invalid desktop state")? {
                data[k] = v.clone();
            }
        }
        for c in data["commands"]
            .as_array_mut()
            .ok_or("invalid command history")?
        {
            if c["state"] == "running" || c["state"]=="authorized" {
                c["state"] = json!("interrupted");
                c["output"] = json!("Agent restarted before this command completed.");
            }
        }
        let root=root.canonicalize().map_err(error)?;
        let terminal_cwd=data["terminal_cwd"].as_str().and_then(|p|Path::new(p).canonicalize().ok()).filter(|p|p.is_dir()).unwrap_or_else(||root.clone());
        let mut w = Self {
            data,
            store: Some(store),
            root,
            terminal_cwd,
            proxy: None,
            training: None,
            rule_baseline: Default::default(),
        };
        if w.data["checkpoints"].as_array().unwrap().is_empty() {
            let mut d = w.data.clone();
            checkpoint(&mut d, "Initial Agent configuration", "system", None);
            w.commit(d)?;
        } else {
            w.commit(w.data.clone())?;
        }
        Ok(w)
    }
    pub fn commit(&mut self, next: Value) -> Result<(), String> {
        let next = clean(&next);
        let store = self
            .store
            .as_ref()
            .ok_or("No encrypted store is attached")?;
        let guard = store.lock().map_err(error)?;
        if guard.writes_stopped() {
            return Err("Storage writes are stopped because disk space is low".into());
        }
        guard.module("desktop").put("state", &next).map_err(error)?;
        self.data = next;
        Ok(())
    }
    pub fn read(&self, name: &str, args: &Value) -> Result<Value, String> {
        match name {
            "traffic.status" => Ok(
                json!({"running":self.proxy.is_some(),"address":self.proxy.as_ref().map(|p|p.address.clone()),"tls":"passthrough","scope":"Explicit HTTP proxy only. HTTPS CONNECT is tunneled without decrypting headers or bodies.","policies":self.data["policies"]}),
            ),
            "traffic.requests" => Ok(json!({"items":self.data["requests"]})),
            "privacy.list" => Ok(json!({"items":self.data["policies"]})),
            "ml.dataset_health" => {
                let labels = self.data["labels"].as_object().unwrap();
                let normal = labels.values().filter(|v| v["label"] == "normal").count();
                Ok(
                    json!({"count":labels.len(),"normal":normal,"suspicious":labels.len()-normal,"minimum":1000,"ready":labels.len()>=1000 && normal>=256,"models":self.data["models"],"active_model":self.data["active_model"],"features":crate::learning::FEATURES,"job":self.training.as_ref().map(|j|json!({"id":j.id,"percent":j.progress.load(std::sync::atomic::Ordering::Relaxed),"cancel_requested":j.cancel.load(std::sync::atomic::Ordering::Relaxed)})),"feature_version":"desktop-observed-1"}),
                )
            }
            "ml.labels" => Ok(
                json!({"labels":self.data["labels"].as_object().unwrap().iter().map(|(k,v)|(k.clone(),json!({"label":v["label"],"at":v["at"]}))).collect::<serde_json::Map<String,Value>>()}),
            ),
            "ml.export_dataset" => {
                let rows: Vec<_> = self.data["labels"].as_object().unwrap().values().collect();
                let offset = args["offset"].as_u64().unwrap_or(0) as usize;
                let limit = args["limit"].as_u64().unwrap_or(200).clamp(1, 200) as usize;
                let page: Vec<_> = rows.iter().skip(offset).take(limit).collect();
                Ok(
                    json!({"_meta":{"features_version":"desktop-observed-1","features":crate::learning::FEATURES,"count":rows.len(),"created":crate::normalize::now_rfc3339()},"items":page,"next_offset":if offset+limit<rows.len(){Some(offset+limit)}else{None}}),
                )
            }
            "ml.score_event" => {
                let id = self.data["active_model"]
                    .as_str()
                    .ok_or("No model has been activated")?;
                let g = self
                    .store
                    .as_ref()
                    .ok_or("No encrypted store")?
                    .lock()
                    .map_err(error)?;
                let value = g
                    .module("models")
                    .get(id)
                    .map_err(error)?
                    .ok_or("Model data is missing")?;
                let forest: crate::learning::Forest =
                    serde_json::from_value(value).map_err(error)?;
                let rows = g.query(200, 0).map_err(error)?;
                Ok(
                    json!({"model":id,"items":rows.iter().map(|e|json!({"event_id":e["event"]["id"],"score":forest.score(&crate::learning::features(e))})).collect::<Vec<_>>()}),
                )
            }
            "terminal.history" => Ok(
                json!({"cwd":self.terminal_cwd,"shell":"bash","uid":unsafe{geteuid()},"items":self.data["commands"].as_array().unwrap().iter().rev().take(10).collect::<Vec<_>>(),"limit":10}),
            ),
            "checkpoints.list" => {
                let mut items = self.data["checkpoints"].as_array().unwrap().clone();
                for cp in &mut items {
                    cp["current"] =
                        json!(cp["config"] == config(&self.data) && cp["path"].is_null());
                    if let Some(path) = cp["path"].as_str() {
                        cp["current_hash"] = read_file(&self.root, path)
                            .ok()
                            .map(|s| json!(hash(&s)))
                            .unwrap_or(Value::Null);
                    }
                }
                Ok(json!({"items":items,"root":self.root}))
            }
            "canvas.get" => {
                let events = self
                    .store
                    .as_ref()
                    .ok_or("No encrypted store")?
                    .lock()
                    .map_err(error)?
                    .query(1000, 0)
                    .map_err(error)?;
                let cats: Vec<_> = self.data["canvas"]["edges"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter_map(|e| {
                        if e[1] == "review" {
                            e[0].as_str()
                                .and_then(|s| s.strip_prefix("source."))
                                .map(str::to_owned)
                        } else {
                            None
                        }
                    })
                    .collect();
                let items: Vec<_> = events
                    .into_iter()
                    .filter(|e| cats.iter().any(|c| e["event"]["category"] == c.as_str()))
                    .collect();
                Ok(
                    json!({"graph":self.data["canvas"],"items":items,"scope":"Routes the loaded event window into this saved review view; capture and firewall are unchanged."}),
                )
            }
            _ => Err(format!("Unknown workspace read {name}: {args}")),
        }
    }
}
extern "C" {
    fn geteuid() -> u32;
    fn kill(pid: i32, sig: i32) -> i32;
    fn setsid() -> i32;
}
fn checkpoint(data: &mut Value, title: &str, actor: &str, file: Option<(&str, &str)>) -> String {
    let now = crate::normalize::now_rfc3339();
    let id = format!(
        "cp-{}-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
        data["checkpoints"].as_array().unwrap().len()
    );
    let cp = json!({"id":id,"title":title,"created":now,"actor":actor,"config":config(data),"path":file.map(|f|f.0),"content":file.map(|f|f.1),"hash":file.map(|f|hash(f.1))});
    let a = data["checkpoints"].as_array_mut().unwrap();
    a.push(cp);
    if a.len() > 100 {
        a.remove(0);
    }
    id
}
fn read_file(root: &Path, p: &str) -> Result<String, String> {
    let path = if Path::new(p).is_absolute() {
        PathBuf::from(p)
    } else {
        root.join(p)
    };
    if std::fs::symlink_metadata(&path)
        .map_err(error)?
        .file_type()
        .is_symlink()
    {
        return Err("Symlinks cannot be checkpointed".into());
    }
    let path = path.canonicalize().map_err(error)?;
    if !path.starts_with(root) {
        return Err("File must be inside the command workspace".into());
    }
    let m = std::fs::metadata(&path).map_err(error)?;
    if !m.is_file() || m.len() > 128 * 1024 {
        return Err("Choose a regular UTF-8 file smaller than 128 KiB".into());
    }
    let s = std::fs::read_to_string(&path).map_err(error)?;
    if clean(&json!(s)) != json!(s) {
        return Err("File contains secrets; refusing to save a lossy checkpoint".into());
    }
    Ok(s)
}
pub fn execute(
    shared: &Shared,
    tool: &str,
    args: &Value,
    actor: &str,
    dry: bool,
) -> Result<Value, String> {
    if dry {
        return Ok(
            json!({"applied":false,"dry_run":true,"would":format!("{tool} {}",clean(args))}),
        );
    }
    if tool == "terminal.run" {
        if !args["native_session"].is_null(){return crate::native_terminal::prepare(shared,args,actor,true);}
        return command(shared, args, actor);
    }
    if tool == "ml.set_label" {
        return label(shared, args, actor);
    }
    if tool == "ml.train" {
        return train(shared, args);
    }
    if tool == "ml.cancel_training" {
        let w = shared.lock().map_err(error)?;
        let job = w.training.as_ref().ok_or("No training job is running")?;
        job.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        return Ok(json!({"applied":true,"cancel_requested":true}));
    }
    if tool == "traffic.start" {
        return crate::traffic::start(shared);
    }
    let mut w = shared.lock().map_err(error)?;
    let mut d = w.data.clone();
    let mut result = json!({"applied":true});
    match tool {
        "traffic.stop" => {
            if let Some(p) = w.proxy.take() {
                p.stop.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            return Ok(result);
        }
        "geo.set_home" => {
            d["geo_home"] = crate::geo::validate_home(args)?;
            result["home"] = d["geo_home"].clone();
        }
        "geo.clear_home" => { d["geo_home"] = Value::Null; }
        "geo.configure" => {
            let directory = args["directory"].as_str().ok_or("Directory required")?;
            crate::geo::configure(Path::new(directory))?;
            d["geo_directory"] = json!(directory);
        }
        "privacy.set_enabled" => {
            let id = args["id"].as_str().ok_or("Policy id required")?;
            let enabled = args["enabled"].as_bool().ok_or("enabled must be boolean")?;
            let p = d["policies"]
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .find(|p| p["id"] == id)
                .ok_or("Policy not found")?;
            result["undo"] = json!({"tool":tool,"args":{"id":id,"enabled":p["enabled"]}});
            p["enabled"] = json!(enabled);
            checkpoint(
                &mut d,
                &format!("Set policy {id} to {enabled}"),
                actor,
                None,
            );
        }
        "ml.activate_model" => {
            let id = args["id"].as_str().ok_or("Model id required")?;
            if !d["models"]
                .as_array()
                .unwrap()
                .iter()
                .any(|m| m["id"] == id)
            {
                return Err("Model not found".into());
            }
            d["active_model"] = json!(id);
            for model in d["models"].as_array_mut().unwrap() {
                model["status"] = json!(if model["id"] == id {
                    "active"
                } else {
                    "inactive"
                });
            }
        }
        "checkpoints.create" => {
            let p = args["path"].as_str().filter(|s| !s.is_empty());
            let content = p.map(|p| read_file(&w.root, p)).transpose()?;
            let id = checkpoint(
                &mut d,
                args["title"].as_str().unwrap_or("Manual checkpoint"),
                actor,
                p.zip(content.as_deref()),
            );
            result["id"] = json!(id);
        }
        "checkpoints.restore" => {
            let id = args["id"].as_str().ok_or("Checkpoint id required")?;
            let cp = d["checkpoints"]
                .as_array()
                .unwrap()
                .iter()
                .find(|c| c["id"] == id)
                .cloned()
                .ok_or("Checkpoint not found")?;
            if let Some(p) = cp["path"].as_str() {
                let current = read_file(&w.root, p)?;
                if args["expected_hash"].as_str() != Some(hash(&current).as_str()) {
                    return Err("File changed since preview; reload before restoring".into());
                }
                checkpoint(&mut d, "Before restoring file", actor, Some((p, &current)));
                w.commit(d.clone())?;
                let target = if Path::new(p).is_absolute() {
                    PathBuf::from(p)
                } else {
                    w.root.join(p)
                };
                let temp = target.with_extension(format!("symbiot-{}", std::process::id()));
                let mut f = std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&temp)
                    .map_err(error)?;
                let outcome = (|| {
                    f.set_permissions(std::fs::metadata(&target).map_err(error)?.permissions())
                        .map_err(error)?;
                    f.write_all(
                        cp["content"]
                            .as_str()
                            .ok_or("Checkpoint content missing")?
                            .as_bytes(),
                    )
                    .map_err(error)?;
                    f.sync_all().map_err(error)?;
                    std::fs::rename(&temp, &target).map_err(error)
                })();
                if outcome.is_err() {
                    let _ = std::fs::remove_file(&temp);
                }
                outcome?;
            } else {
                checkpoint(&mut d, "Before restoring configuration", actor, None);
                for k in ["policies", "rule_overrides", "canvas"] {
                    d[k] = cp["config"][k].clone();
                }
                checkpoint(&mut d, "Restored configuration", actor, None);
            }
        }
        "canvas.save" => {
            let graph = &args["graph"];
            validate_graph(graph)?;
            d["canvas"] = graph.clone();
            checkpoint(&mut d, "Updated Canvas routing", actor, None);
        }
        "rules.set_enabled" => {
            let id = args["id"].as_str().ok_or("Rule id required")?;
            result["undo"] = json!({"tool":tool,"args":{"id":id,"enabled":d["rule_overrides"][id].as_bool().unwrap_or(*w.rule_baseline.get(id).ok_or("Rule not found")?)}});
            d["rule_overrides"][id] =
                json!(args["enabled"].as_bool().ok_or("enabled must be boolean")?);
            checkpoint(&mut d, &format!("Updated rule {id}"), actor, None);
        }
        _ => return Err(format!("Unsupported service operation {tool}")),
    }
    w.commit(d)?;
    Ok(result)
}
pub fn validate_graph(g: &Value) -> Result<(), String> {
    let nodes = g["nodes"].as_array().ok_or("Graph nodes required")?;
    let edges = g["edges"].as_array().ok_or("Graph edges required")?;
    if nodes.len() > 5 || edges.len() > 4 {
        return Err("Graph limit exceeded".into());
    }
    let mut ids = std::collections::HashSet::new();
    for n in nodes {
        let id = n["id"].as_str().ok_or("Node id required")?;
        if ![
            "source.process",
            "source.network",
            "source.dns",
            "source.agent",
            "review",
        ]
        .contains(&id)
            || !ids.insert(id)
        {
            return Err("Unknown or duplicate node".into());
        }
        for k in ["x", "y"] {
            if !n[k]
                .as_f64()
                .is_some_and(|v| v.is_finite() && (-5000.0..=5000.0).contains(&v))
            {
                return Err("Invalid node position".into());
            }
        }
    }
    let mut seen = std::collections::HashSet::new();
    for e in edges {
        let a = e[0].as_str().ok_or("Edge source required")?;
        let b = e[1].as_str().ok_or("Edge sink required")?;
        if !a.starts_with("source.")
            || b != "review"
            || !ids.contains(a)
            || !ids.contains(b)
            || !seen.insert((a, b))
        {
            return Err("Connect a source to the review sink once".into());
        }
    }
    Ok(())
}
fn command(shared: &Shared, args: &Value, actor: &str) -> Result<Value, String> {
    use std::os::unix::process::CommandExt;
    let cmd = args["command"]
        .as_str()
        .filter(|s| !s.trim().is_empty() && s.len() <= 8192)
        .ok_or("Command must be 1..8192 bytes")?
        .to_owned();
    if unsafe { geteuid() } == 0 {
        return Err("Watched commands require an unprivileged Agent; refusing to run an arbitrary root shell".into());
    }
    let mut w = shared.lock().map_err(error)?;
    if w.data["commands"]
        .as_array()
        .unwrap()
        .iter()
        .any(|c| c["state"] == "running")
    {
        return Err("A command is already running".into());
    }
    let id = format!(
        "cmd-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    use std::os::fd::AsRawFd;
    let (mut cwd_read,cwd_write)=std::os::unix::net::UnixStream::pair().map_err(error)?;
    cwd_read.set_read_timeout(Some(std::time::Duration::from_millis(250))).map_err(error)?;
    let cwd_fd=cwd_write.as_raw_fd();
    // Cwd travels over a private descriptor, never mixed with user output or
    // interpreted as shell code. The EXIT trap preserves the command status.
    let script=format!("trap '__symbiot_exit=$?; builtin pwd -P >&3; exit \"$__symbiot_exit\"' EXIT\n{cmd}");
    let cwd=w.terminal_cwd.clone();
    let mut child = std::process::Command::new("/bin/bash");
    child
        .args(["--noprofile", "--norc", "-c", &script])
        .current_dir(&cwd)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    unsafe {
        child.pre_exec(move || {
            if (cwd_fd!=3 && libc::dup2(cwd_fd,3)<0) || libc::fcntl(3,libc::F_SETFD,0)<0 || setsid() < 0 {
                Err(std::io::Error::last_os_error())
            } else {
                Ok(())
            }
        });
    }
    let mut process = child.spawn().map_err(error)?;
    drop(cwd_write);
    let pid = process.id();
    let mut d = w.data.clone();
    d["commands"].as_array_mut().unwrap().push(clean(&json!({"id":id,"command":cmd,"cwd":cwd,"actor":actor,"started":crate::normalize::now_rfc3339(),"state":"running","output":"","pid":pid})));
    if d["commands"].as_array().unwrap().len() > 100 {
        d["commands"].as_array_mut().unwrap().remove(0);
    }
    if let Err(e) = w.commit(d) {
        unsafe {
            kill(-(pid as i32), 9);
        }
        let _ = process.wait();
        return Err(e);
    }
    drop(w);
    let out = process.stdout.take().unwrap();
    let err = process.stderr.take().unwrap();
    let a = std::thread::spawn(move || drain_output(out));
    let b = std::thread::spawn(move || drain_output(err));
    let shared = shared.clone();
    let returned = id.clone();
    std::thread::spawn(move || {
        let start = std::time::Instant::now();
        let mut timed_out = false;
        let status = loop {
            match process.try_wait() {
                Ok(Some(s)) => break Some(s),
                Ok(None) if start.elapsed() < std::time::Duration::from_secs(20) => {
                    std::thread::sleep(std::time::Duration::from_millis(50))
                }
                _ => {
                    timed_out = true;
                    unsafe {
                        kill(-(pid as i32), 9);
                    }
                    break process.wait().ok();
                }
            }
        };
        unsafe {
            kill(-(pid as i32), 9);
        }
        let mut cwd_bytes=Vec::new();
        let _=(&mut cwd_read).take(4097).read_to_end(&mut cwd_bytes);
        let next_cwd=if cwd_bytes.len()<=4096 {std::str::from_utf8(&cwd_bytes).ok().and_then(|p|p.strip_suffix('\n')).and_then(|p|Path::new(p).canonicalize().ok()).filter(|p|p.is_dir())}else{None};
        let stdout = a.join().unwrap_or_default();
        let stderr = b.join().unwrap_or_default();
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&stdout),
            String::from_utf8_lossy(&stderr)
        );
        let mut text = text.chars().take(32768).collect::<String>();
        if stdout.len() + stderr.len() >= 32768 {
            text.push_str("\n[output capped at 32,768 characters]");
        }
        if let Ok(mut w) = shared.lock() {
            let mut d = w.data.clone();
            if let Some(cwd)=next_cwd {w.terminal_cwd=cwd;d["terminal_cwd"]=json!(w.terminal_cwd);}
            if let Some(c) = d["commands"]
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .find(|c| c["id"] == id)
            {
                c["state"] = json!(if timed_out { "timed_out" } else { "completed" });
                c["exit_code"] = json!(status.and_then(|s| s.code()));
                c["output"] = clean(&json!(text));
                c["finished"] = json!(crate::normalize::now_rfc3339());
            }
            if let Err(e) = w.commit(d) {
                eprintln!("symbiotd: command result could not be saved: {e}");
            }
        }
    });
    Ok(json!({"applied":true,"command_id":returned,"state":"running"}))
}

pub struct TrainingJob {
    pub id: String,
    pub cancel: Arc<std::sync::atomic::AtomicBool>,
    pub progress: Arc<std::sync::atomic::AtomicUsize>,
}
fn label(shared: &Shared, args: &Value, actor: &str) -> Result<Value, String> {
    if crate::toolapi::actor_kind(actor) != "human" {
        return Err("Only a local human may commit training labels".into());
    }
    let ids: Vec<String> = if let Some(a) = args["event_ids"].as_array() {
        if a.is_empty() || a.len() > 500 {
            return Err("Choose 1..500 events".into());
        }
        a.iter()
            .map(|id| {
                id.as_str()
                    .map(str::to_owned)
                    .ok_or("Event ids must be strings".into())
            })
            .collect::<Result<_, String>>()?
    } else {
        vec![args["event_id"]
            .as_str()
            .ok_or("Event id required")?
            .to_owned()]
    };
    let label = args["label"]
        .as_str()
        .filter(|l| ["normal", "suspicious", "anomaly", "exclude"].contains(l))
        .ok_or("Choose normal, suspicious, anomaly or exclude")?;
    let mut w = shared.lock().map_err(error)?;
    let mut d = w.data.clone();
    let store = w
        .store
        .as_ref()
        .ok_or("No encrypted store")?
        .lock()
        .map_err(error)?;
    for id in &ids {
        if label == "exclude" {
            d["labels"].as_object_mut().unwrap().remove(id);
            continue;
        }
        let event = store
            .event_by_id(id)
            .map_err(error)?
            .ok_or("An event no longer exists; no labels were changed")?;
        d["labels"][id] = json!({"event_id":id,"event":event,"label":label,"features":crate::learning::features(&event),"features_version":"desktop-observed-1","by":{"type":"human","id":actor},"at":crate::normalize::now_rfc3339(),"source":"manual"});
    }
    if d["labels"].as_object().unwrap().len() > 10000 {
        return Err("Dataset limit is 10,000 events".into());
    }
    drop(store);
    w.commit(d)?;
    Ok(json!({"applied":true,"persisted":true,"changed":ids.len()}))
}
fn train(shared: &Shared, args: &Value) -> Result<Value, String> {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    let mut w = shared.lock().map_err(error)?;
    if w.training.is_some() {
        return Err("CONFLICT: a training job is already running".into());
    }
    let labels: Vec<Value> = w.data["labels"]
        .as_object()
        .unwrap()
        .values()
        .cloned()
        .collect();
    let rows: Vec<Vec<f64>> = labels
        .iter()
        .filter(|v| v["label"] == "normal")
        .map(|v| serde_json::from_value(v["features"].clone()).unwrap())
        .collect();
    if labels.len() < 1000 || rows.len() < 256 {
        return Err(
            "CONFLICT: training requires 1,000 human labels including 256 normal events".into(),
        );
    }
    let tag = format!("v{}", w.data["models"].as_array().unwrap().len() + 1);
    let cancel = Arc::new(AtomicBool::new(false));
    let progress = Arc::new(AtomicUsize::new(0));
    let id = format!("train-{tag}");
    w.training = Some(TrainingJob {
        id: id.clone(),
        cancel: cancel.clone(),
        progress: progress.clone(),
    });
    drop(w);
    let shared = shared.clone();
    let seed = args["seed"].as_u64().unwrap_or(42);
    std::thread::spawn(move || {
        extern "C" {
            fn setpriority(which: i32, who: u32, prio: i32) -> i32;
        }
        unsafe {
            setpriority(0, 0, 19);
        }
        let started = std::time::Instant::now();
        let forest = crate::learning::Forest::train_with_progress(&rows, seed, |pct| {
            progress.store(pct, Ordering::Relaxed);
            !cancel.load(Ordering::Relaxed)
        });
        if let Some(forest) = forest {
            let scores: Vec<_> = labels
                .iter()
                .map(|l| {
                    let f: Vec<f64> = serde_json::from_value(l["features"].clone()).unwrap();
                    (forest.score(&f), l["label"] != "normal")
                })
                .collect();
            let mut threshold = -0.5;
            let mut best = -1.;
            for i in 0..=100 {
                let t = -0.8 + 0.5 * i as f64 / 100.;
                let tp = scores.iter().filter(|(s, b)| *b && *s < t).count() as f64;
                let fp = scores.iter().filter(|(s, b)| !*b && *s < t).count() as f64;
                let missed = scores.iter().filter(|(s, b)| *b && *s >= t).count() as f64;
                let f1 = if 2. * tp + fp + missed > 0. {
                    2. * tp / (2. * tp + fp + missed)
                } else {
                    0.
                };
                if f1 > best {
                    threshold = t;
                    best = f1;
                }
            }
            let predicted = scores.iter().filter(|(s, _)| *s < threshold).count();
            let tp = scores.iter().filter(|(s, b)| *b && *s < threshold).count();
            let mut meta = forest.metadata();
            meta["id"] = json!(tag);
            meta["tag"] = json!(tag);
            meta["created"] = json!(crate::normalize::now_rfc3339());
            meta["status"] = json!("inactive");
            meta["trained_on"] = json!(rows.len());
            meta["threshold"] = json!(threshold);
            meta["anomaly_rate"] = json!(predicted as f64 / scores.len() as f64);
            meta["precision"] = if predicted > 0 {
                json!(tp as f64 / predicted as f64)
            } else {
                Value::Null
            };
            meta["validation"]=json!("Threshold selected using human labels; precision is a training-set estimate, not held-out validation.");
            meta["train_seconds"] = json!(started.elapsed().as_secs_f64());
            if let Ok(mut w) = shared.lock() {
                if !cancel.load(Ordering::Relaxed) {
                    let outcome = (|| {
                        w.store
                            .as_ref()
                            .ok_or("No encrypted store".to_owned())?
                            .lock()
                            .map_err(error)?
                            .module("models")
                            .put(&tag, &serde_json::to_value(forest).map_err(error)?)
                            .map_err(error)?;
                        let mut d = w.data.clone();
                        d["models"].as_array_mut().unwrap().push(meta);
                        w.commit(d)
                    })();
                    if let Err(e) = outcome {
                        eprintln!("symbiotd: training failed to save: {e}");
                    }
                }
                w.training = None;
            }
        } else if let Ok(mut w) = shared.lock() {
            w.training = None;
        }
    });
    Ok(json!({"applied":true,"job_id":id,"state":"training"}))
}

fn drain_output(mut reader: impl Read) -> Vec<u8> {
    let mut result = Vec::new();
    let mut buffer = [0; 4096];
    loop {
        match reader.read(&mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                let keep = n.min(32768usize.saturating_sub(result.len()));
                result.extend_from_slice(&buffer[..keep]);
            }
        }
    }
    result
}

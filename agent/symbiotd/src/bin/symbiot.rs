//! `symbiot` — the CLI.
//!
//! `03-agent/13-cli-and-packaging/commands`, behaviours 1, 2, 8 and 9 (the
//! increment 0 subset). Everything goes over the tool API socket, never by
//! reading the Agent's files — that is **D-071**, which S10 raised after
//! finding `symbiot status` told any non-root user "not protecting this
//! machine" because `/var/lib/symbiot` is 0700 root.

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;

const DEFAULT_SOCKET: &str = "/run/symbiot/symbiotd.sock";

fn arg(args: &[String], key: &str) -> Option<String> {
    args.iter().position(|a| a == &format!("--{key}")).and_then(|i| args.get(i + 1)).cloned()
}

fn has(args: &[String], key: &str) -> bool {
    args.iter().any(|a| a == &format!("--{key}"))
}

struct Client {
    stream: UnixStream,
    reader: BufReader<UnixStream>,
    next: i64,
}

impl Client {
    /// Behaviour 9: a missing socket or a permission denial prints a PLAIN FIX,
    /// not an errno. Someone reading this is trying to get their machine
    /// protected, and "Permission denied (os error 13)" does not tell them how.
    fn connect(path: &PathBuf, json_mode: bool) -> Result<Self, i32> {
        match UnixStream::connect(path) {
            Ok(s) => {
                let reader = BufReader::new(s.try_clone().expect("clone"));
                Ok(Self { stream: s, reader, next: 0 })
            }
            Err(e) => {
                let (code, fix) = match e.kind() {
                    std::io::ErrorKind::NotFound => (
                        "NOT_FOUND",
                        format!(
                            "No Agent is listening on {}.\n\
                             Is symbiotd running? Try: sudo systemctl start symbiotd",
                            path.display()
                        ),
                    ),
                    std::io::ErrorKind::PermissionDenied => (
                        "DENIED_BY_ACTOR",
                        format!(
                            "You are not allowed to talk to the Agent on {}.\n\
                             Add yourself to the symbiot group: \
                             sudo usermod -aG symbiot $USER\n\
                             Then log out and back in for the group to take effect.",
                            path.display()
                        ),
                    ),
                    _ => ("INTERNAL", format!("Cannot reach the Agent: {e}")),
                };
                if json_mode {
                    println!("{}", json!({"ok": false, "error": {"code": code,
                                                                 "message": fix}}));
                } else {
                    eprintln!("{fix}");
                }
                Err(1)
            }
        }
    }

    fn call(&mut self, method: &str, params: Value) -> Result<Value, (String, String)> {
        self.next += 1;
        let msg = json!({"jsonrpc":"2.0","id":self.next,"method":method,"params":params});
        let line = serde_json::to_string(&msg).expect("serialize") + "\n";
        self.stream.write_all(line.as_bytes()).map_err(|e| {
            ("INTERNAL".to_string(), e.to_string())
        })?;
        self.stream.flush().ok();
        loop {
            let mut buf = String::new();
            match self.reader.read_line(&mut buf) {
                Ok(0) => return Err(("INTERNAL".into(), "the Agent closed the connection".into())),
                Ok(_) => {}
                Err(e) => return Err(("INTERNAL".into(), e.to_string())),
            }
            let v: Value = match serde_json::from_str(&buf) {
                Ok(v) => v,
                Err(_) => continue,
            };
            // Skip notifications (events.push) while waiting for our reply.
            if v.get("id").and_then(|i| i.as_i64()) != Some(self.next) {
                continue;
            }
            if let Some(err) = v.get("error") {
                let code = err["data"]["code"].as_str().unwrap_or("INTERNAL").to_string();
                let msg = err["message"].as_str().unwrap_or("error").to_string();
                return Err((code, msg));
            }
            return Ok(v.get("result").cloned().unwrap_or(Value::Null));
        }
    }

    fn hello(&mut self) -> Result<Value, (String, String)> {
        self.call("system.hello", json!({"client":"symbiot-cli",
                                         "client_version": env!("CARGO_PKG_VERSION"),
                                         "protocol":"1.0","features":["subscriptions"]}))
    }

    fn read_push(&mut self) -> Option<Value> {
        let mut buf = String::new();
        match self.reader.read_line(&mut buf) {
            Ok(0) | Err(_) => None,
            Ok(_) => serde_json::from_str(&buf).ok(),
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let json_mode = has(&args, "json");
    let socket = arg(&args, "socket")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(DEFAULT_SOCKET));
    let cmd = args.get(1).map(String::as_str).unwrap_or("help");

    let code = match cmd {
        "status" => cmd_status(&socket, json_mode),
        "events" => match args.get(2).map(String::as_str) {
            Some("tail") => cmd_events_tail(&socket, json_mode, arg(&args, "category")),
            _ => {
                eprintln!("usage: symbiot events tail [--category <c>] [--json]");
                2
            }
        },
        "version" | "--version" => {
            println!("symbiot {}", env!("CARGO_PKG_VERSION"));
            0
        }
        _ => {
            eprintln!(
                "symbiot — talk to the Symbiot Agent\n\n\
                 symbiot status [--json]                  how this machine is doing\n\
                 symbiot events tail [--category <c>]     live events, one per line\n\
                 symbiot version\n\n\
                 Options: --socket <path>, --json\n\n\
                 Increment 0 ships these two commands. alerts, scan, tools and\n\
                 kill-switch arrive with the increments that implement them."
            );
            if cmd == "help" { 0 } else { 2 }
        }
    };
    std::process::exit(code);
}

/// Behaviour 1: capture state, latency, module health, kill switch, active
/// profile and version in **15 lines or fewer**.
fn cmd_status(socket: &PathBuf, json_mode: bool) -> i32 {
    let mut c = match Client::connect(socket, json_mode) {
        Ok(c) => c,
        Err(code) => return code,
    };
    if let Err((code, msg)) = c.hello() {
        return fail(json_mode, &code, &msg);
    }
    let s = match c.call("system.status", json!({})) {
        Ok(v) => v,
        Err((code, msg)) => return fail(json_mode, &code, &msg),
    };
    if json_mode {
        // Behaviour 8: machine output EXACTLY the contract shape — the
        // system.status result verbatim, not a reformatting of it.
        println!("{s}");
        return 0;
    }

    let capturing = s["capture"].as_str() == Some("capturing");
    let mut lines: Vec<String> = Vec::new();
    lines.push(format!(
        "This machine is {}",
        if capturing { "being watched." } else { "NOT being watched right now." }
    ));
    lines.push(String::new());
    lines.push(format!("  Capture        {}", s["capture"].as_str().unwrap_or("?")));
    lines.push(format!(
        "  Latency        net {} ms · proc {} ms",
        s["latency"]["net_ms"].as_u64().unwrap_or(0),
        s["latency"]["proc_ms"].as_u64().unwrap_or(0)
    ));
    lines.push(format!(
        "  Events         {:.0}/s, {} dropped in the last 5 min",
        s["events_per_sec"].as_f64().unwrap_or(0.0),
        s["drops_last_5m"].as_u64().unwrap_or(0)
    ));
    lines.push(format!(
        "  Resources      {:.1}% of a core, {:.0} MB",
        s["cpu_pct"].as_f64().unwrap_or(0.0),
        s["rss_mb"].as_f64().unwrap_or(0.0)
    ));
    let modules = s["modules"].as_array().cloned().unwrap_or_default();
    let bad: Vec<&Value> = modules.iter().filter(|m| m["health"] != "ok").collect();
    lines.push(format!(
        "  Modules        {} running{}",
        modules.len(),
        if bad.is_empty() {
            ", all healthy".to_string()
        } else {
            format!(", {} not healthy", bad.len())
        }
    ));
    for m in bad.iter().take(3) {
        lines.push(format!(
            "                 ! {} is {}",
            m["id"].as_str().unwrap_or("?"),
            m["health"].as_str().unwrap_or("?")
        ));
    }
    lines.push(format!(
        "  Kill switch    {}",
        s["kill_switch"].as_str().unwrap_or("off")
    ));
    lines.push(format!(
        "  Profile        {}",
        s["active_profile"].as_str().unwrap_or("?")
    ));
    lines.push(format!("  Version        {}", s["version"].as_str().unwrap_or("?")));

    // Behaviour 1's budget is a promise about readability, so it is enforced
    // here rather than hoped for: an unhealthy-module list could otherwise
    // push a long status past it.
    debug_assert!(lines.len() <= 15, "status is {} lines, over the 15 the spec allows",
                  lines.len());
    for l in lines.iter().take(15) {
        println!("{l}");
    }
    0
}

/// Behaviour 2: `HH:MM:SS  CATEGORY  process  summary`, one line each.
fn cmd_events_tail(socket: &PathBuf, json_mode: bool, category: Option<String>) -> i32 {
    let mut c = match Client::connect(socket, json_mode) {
        Ok(c) => c,
        Err(code) => return code,
    };
    if let Err((code, msg)) = c.hello() {
        return fail(json_mode, &code, &msg);
    }
    let where_ = match &category {
        Some(cat) => json!({"category": cat}),
        None => json!({}),
    };
    if let Err((code, msg)) = c.call("events.subscribe", where_) {
        return fail(json_mode, &code, &msg);
    }
    loop {
        let Some(note) = c.read_push() else { return 0 };
        if note["method"].as_str() != Some("events.push") {
            continue;
        }
        let items = note["params"]["items"].as_array().cloned().unwrap_or_default();
        let dropped = note["params"]["dropped"].as_u64().unwrap_or(0);
        if dropped > 0 && !json_mode {
            eprintln!("({dropped} events skipped for display)");
        }
        for e in items {
            if json_mode {
                println!("{e}");
            } else {
                println!("{}", one_line(&e));
            }
        }
        use std::io::Write as _;
        let _ = std::io::stdout().flush();
    }
}

fn one_line(e: &Value) -> String {
    let ts = e["@timestamp"].as_str().unwrap_or("");
    let hhmmss = if ts.len() >= 19 { &ts[11..19] } else { "--:--:--" };
    let cat = e["event"]["category"].as_str().unwrap_or("?");
    let who = e["process"]["name"]
        .as_str()
        .or_else(|| e["event"]["module"].as_str())
        .unwrap_or("-");
    format!("{hhmmss}  {:<9}  {:<16}  {}", cat.to_uppercase(), who, summary(e))
}

fn summary(e: &Value) -> String {
    match e["event"]["category"].as_str().unwrap_or("") {
        "process" if e["event"]["type"] == "end" => {
            format!("exited (pid {})", e["process"]["pid"].as_i64().unwrap_or(0))
        }
        "process" => {
            let args = e["process"]["args"].as_array().cloned().unwrap_or_default();
            let joined: Vec<&str> = args.iter().filter_map(|a| a.as_str()).collect();
            if joined.is_empty() {
                e["process"]["executable"].as_str().unwrap_or("started").to_string()
            } else {
                joined.join(" ")
            }
        }
        "network" => format!(
            "{} → {}:{}",
            e["network"]["transport"].as_str().unwrap_or("tcp"),
            e["destination"]["ip"].as_str().unwrap_or("?"),
            e["destination"]["port"].as_i64().unwrap_or(0)
        ),
        "dns" => format!("resolved {}", e["dns"]["question"]["name"].as_str().unwrap_or("?")),
        "agent" => format!(
            "{} ({})",
            e["event"]["action"].as_str().unwrap_or("?"),
            e["symbiot"]["agent"]["version"].as_str().unwrap_or("")
        ),
        _ => e["event"]["action"].as_str().unwrap_or("-").to_string(),
    }
}

/// Behaviour 8: exit non-zero with the ERROR CODE NAME, so a script can branch
/// on it without parsing prose.
fn fail(json_mode: bool, code: &str, message: &str) -> i32 {
    if json_mode {
        println!("{}", json!({"ok": false, "error": {"code": code, "message": message}}));
    } else {
        eprintln!("{code}: {message}");
    }
    1
}

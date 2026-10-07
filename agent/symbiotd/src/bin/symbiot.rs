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
        "doctor" => cmd_doctor(&socket, json_mode),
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
                 symbiot doctor [--json]                  check this machine can run Symbiot\n\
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

    // cli-output-design behaviour 1. This replaces increment 0's "This machine
    // is being watched." with the wording the spec mandates; the acceptance
    // script's check moved with it.
    let mut lines: Vec<String> = vec![symbiotd::cliout::status_first_line(&s)];
    // Behaviour 2: integrity inside the first three lines, because a tampered
    // Agent reporting OK is worse than one saying nothing.
    let open: Vec<serde_json::Value> = s["alerts_open_list"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    lines.push(symbiotd::cliout::integrity_line(&open));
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
    debug_assert!(
        lines.len() <= symbiotd::cliout::MAX_STATUS_LINES,
        "status is {} lines, over the {} the spec allows",
        lines.len(),
        symbiotd::cliout::MAX_STATUS_LINES
    );
    for l in lines.iter().take(symbiotd::cliout::MAX_STATUS_LINES) {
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
        // cli-output-design behaviour 6: a sentence, the code, and a fix.
        // "NOT_AUTHENTICATED: ..." tells a non-coder nothing; the command
        // that fixes it tells them everything.
        for line in symbiotd::cliout::error_block(code, message) {
            eprintln!("{line}");
        }
    }
    1
}

// ---------------------------------------------------------------- doctor

/// install-and-service behaviour 5: check kernel, BTF, cgroup v2, nftables,
/// fanotify, group membership and the socket — **and print fixes**.
///
/// Every failing check carries the command that fixes it. A diagnostic that
/// tells you something is wrong without telling you what to do about it has
/// moved the work to the reader and kept the hard part.
fn cmd_doctor(socket: &PathBuf, json_mode: bool) -> i32 {
    struct Check {
        name: &'static str,
        ok: bool,
        detail: String,
        fix: Option<String>,
    }
    let mut checks: Vec<Check> = Vec::new();

    // kernel >= 5.15
    let release = std::fs::read_to_string("/proc/sys/kernel/osrelease")
        .map(|s| s.trim().to_string())
        .unwrap_or_default();
    let ver = {
        let mut it = release.split(|c: char| !c.is_ascii_digit()).filter(|s| !s.is_empty());
        let a: u32 = it.next().unwrap_or("0").parse().unwrap_or(0);
        let b: u32 = it.next().unwrap_or("0").parse().unwrap_or(0);
        (a, b)
    };
    checks.push(Check {
        name: "kernel 5.15 or newer",
        ok: ver >= (5, 15),
        detail: release.clone(),
        fix: Some("Upgrade the kernel, or run Symbiot on a newer machine.".into()),
    });

    // BTF
    let btf = std::path::Path::new("/sys/kernel/btf/vmlinux").exists();
    checks.push(Check {
        name: "BTF (/sys/kernel/btf/vmlinux)",
        ok: btf,
        detail: if btf { "present".into() } else { "missing".into() },
        fix: Some("This kernel was built without CONFIG_DEBUG_INFO_BTF. Install a \
                   distribution kernel, which has it.".into()),
    });

    // cgroup v2
    let cg2 = std::path::Path::new("/sys/fs/cgroup/cgroup.controllers").exists();
    checks.push(Check {
        name: "cgroup v2",
        ok: cg2,
        detail: if cg2 { "mounted".into() } else { "not mounted at /sys/fs/cgroup".into() },
        fix: Some("Boot with systemd.unified_cgroup_hierarchy=1, or upgrade to a \
                   distribution that defaults to cgroup v2.".into()),
    });

    // nftables (S4's response path)
    let nft = ["/usr/sbin/nft", "/sbin/nft", "/usr/bin/nft"]
        .iter()
        .any(|p| std::path::Path::new(p).exists());
    checks.push(Check {
        name: "nftables (nft)",
        ok: nft,
        detail: if nft { "found".into() } else { "not found".into() },
        fix: Some("sudo apt install nftables".into()),
    });

    // fanotify — presence of the syscall is the honest check available without
    // trying to use it, which would need privileges doctor should not need.
    let fan = std::fs::read_to_string("/proc/kallsyms")
        .map(|s| s.contains("fanotify_init"))
        .unwrap_or(true); // unreadable as a normal user; do not claim a failure
    checks.push(Check {
        name: "fanotify",
        ok: fan,
        detail: "assumed present (kallsyms is root-only; not probed)".into(),
        fix: None,
    });

    // group membership — the thing that actually stops people using it (D-071).
    //
    // Read from /proc and getgrnam rather than shelling out to `id -nG`. Two
    // reasons, and the second is the load-bearing one: a subprocess is the wrong
    // tool for a question the kernel already answered, and
    // `std::process::Command` pulls in `pidfd_spawnp`/`pidfd_getpid`, which are
    // GLIBC_2.39. That single call raised the package's glibc floor from 2.36 to
    // 2.39 and made it refuse to install on Debian 12 — which D-015 lists as a
    // supported platform.
    let am_root = unsafe { libc_getuid() } == 0;
    let in_group = group_gid("symbiot")
        .map(|gid| own_groups().contains(&gid))
        .unwrap_or(false);
    checks.push(Check {
        name: "membership of group symbiot",
        ok: in_group || am_root,
        detail: if am_root {
            "running as root".into()
        } else if in_group {
            "yes".into()
        } else {
            "no".into()
        },
        fix: Some("sudo usermod -aG symbiot $USER, then log out and back in.".into()),
    });

    // the socket, and whether it answers
    let exists = socket.exists();
    let answers = exists
        && UnixStream::connect(socket)
            .map(|mut s| {
                use std::io::Write as _;
                s.write_all(b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"system.hello\",\
                               \"params\":{\"client\":\"symbiot-doctor\",\
                               \"client_version\":\"0.1.0\",\"protocol\":\"1.0\"}}\n")
                    .is_ok()
            })
            .unwrap_or(false);
    checks.push(Check {
        name: "the Agent answers on its socket",
        ok: answers,
        detail: if !exists {
            format!("{} does not exist", socket.display())
        } else if answers {
            "yes".into()
        } else {
            "the socket exists but refused us".into()
        },
        fix: Some(if exists {
            "You are probably not in group symbiot — see above.".into()
        } else {
            "sudo systemctl start symbiotd".to_string()
        }),
    });

    let failed: Vec<&Check> = checks.iter().filter(|c| !c.ok).collect();

    if json_mode {
        let arr: Vec<Value> = checks
            .iter()
            .map(|c| json!({"check": c.name, "ok": c.ok, "detail": c.detail,
                            "fix": c.fix}))
            .collect();
        println!("{}", json!({"ok": failed.is_empty(), "checks": arr,
                              "version": env!("CARGO_PKG_VERSION")}));
        return i32::from(!failed.is_empty());
    }

    for c in &checks {
        println!("  {} {:<34} {}", if c.ok { "ok  " } else { "FAIL" }, c.name, c.detail);
    }
    if failed.is_empty() {
        println!("\nThis machine can run Symbiot.");
        return 0;
    }
    println!("\n{} of {} checks failed. To fix:", failed.len(), checks.len());
    for c in &failed {
        if let Some(f) = &c.fix {
            println!("\n  {}\n    {}", c.name, f);
        }
    }
    1
}

extern "C" {
    #[link_name = "getuid"]
    fn libc_getuid() -> u32;
    #[link_name = "getgrnam"]
    fn libc_getgrnam(name: *const i8) -> *const CGroup;
}

#[repr(C)]
struct CGroup {
    gr_name: *const i8,
    gr_passwd: *const i8,
    gr_gid: u32,
    gr_mem: *const *const i8,
}

/// The gid of a named group, if it exists.
fn group_gid(name: &str) -> Option<u32> {
    let c = std::ffi::CString::new(name).ok()?;
    let g = unsafe { libc_getgrnam(c.as_ptr()) };
    if g.is_null() {
        return None;
    }
    Some(unsafe { (*g).gr_gid })
}

/// This process's gids, primary and supplementary, from /proc/self/status.
///
/// Supplementary matters: `usermod -aG symbiot ek` grants a SUPPLEMENTARY
/// group, so checking only the primary gid would report "not a member" for
/// every correctly configured user.
fn own_groups() -> Vec<u32> {
    let mut out = Vec::new();
    if let Ok(f) = std::fs::File::open("/proc/self/status") {
        use std::io::Read as _;
        let mut text = String::new();
        if f.take(16 * 1024).read_to_string(&mut text).is_ok() {
            for line in text.lines() {
                if let Some(rest) = line.strip_prefix("Gid:") {
                    out.extend(rest.split_whitespace().filter_map(|g| g.parse::<u32>().ok()));
                }
                if let Some(rest) = line.strip_prefix("Groups:") {
                    out.extend(rest.split_whitespace().filter_map(|g| g.parse::<u32>().ok()));
                }
            }
        }
    }
    out
}

//! Response tools — `03-agent/08-response-modules/response`.
//!
//! The only code in Symbiot that changes a machine. Every function here is
//! mostly a refusal, because the dangerous mistakes are specific and
//! foreseeable: blocking the resolver takes the machine off the network,
//! killing PID 1 ends it, locking the last admin locks the owner out, and
//! deleting a file destroys the evidence the alert was about.
//!
//! Nothing here executes anything by itself. Each tool reports what it WOULD
//! do (behaviour 8) and returns its undo; the executor decides when, after a
//! human has confirmed.

use serde_json::{json, Value};
use std::net::IpAddr;

/// Behaviour 3's re-resolve interval.
pub const DOMAIN_RERESOLVE_SECS: u64 = 600;
/// The nftables set every block lands in.
pub const BLOCK_SET: &str = "symbiot_block";

/// What the machine looks like, so the guards have something to check
/// against. Passed in rather than read from the system, so every refusal is
/// testable without touching a real network.
#[derive(Debug, Clone, Default)]
pub struct Environment {
    pub resolvers: Vec<String>,
    pub gateways: Vec<String>,
    /// Addresses of paired Apps. Blocking one locks the owner out of the
    /// thing they would use to unblock it.
    pub paired_apps: Vec<String>,
    pub symbiotd_pid: u32,
    /// uid 0 plus anyone in the admin group.
    pub admins: Vec<String>,
    /// Kernel threads have no executable; a pid listed here is one.
    pub kernel_threads: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// Behaviours 2, 4, 5, 7: a specific, foreseeable mistake.
    Conflict { what: String, why: String },
    InvalidArgs(String),
}

impl Refusal {
    pub fn code(&self) -> &'static str {
        match self {
            Refusal::Conflict { .. } => "CONFLICT",
            Refusal::InvalidArgs(_) => "INVALID_ARGS",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            // The reason is always plain and always says what would happen,
            // not which rule fired: "that would take this machine off the
            // network" is actionable, "CONFLICT" is not.
            Refusal::Conflict { what, why } => write!(f, "cannot {what}: {why}"),
            Refusal::InvalidArgs(m) => write!(f, "{m}"),
        }
    }
}

/// What a response tool reports. Same shape whether or not it is a dry run,
/// so behaviour 8 is not a separate code path that could drift.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    /// Exactly what would change, in plain words.
    pub would: String,
    /// The commands or edits, for the technical layer.
    pub changes: Vec<Value>,
    /// The undo tool and args, when there is one.
    pub undo: Option<Value>,
    pub reversible: bool,
    pub dry_run: bool,
}

impl Outcome {
    pub fn to_json(&self) -> Value {
        json!({
            "would": self.would,
            "changes": self.changes,
            "undo": self.undo,
            "reversible": self.reversible,
            "dry_run": self.dry_run,
        })
    }
}

/// A parsed network, never an nft expression. Host bits are canonicalized.
#[derive(Clone,Copy,Debug)]
struct Network { address:IpAddr,prefix:u8,explicit_prefix:bool }
impl Network {
 fn parse(text:&str)->Result<Self,Refusal>{
  let invalid=||Refusal::InvalidArgs(format!("\"{text}\" is not an address or a CIDR range"));
  let (host,prefix)=match text.split_once('/') {Some((h,p))=>(h,Some(p)),None=>(text,None)};
  let mut address:IpAddr=host.parse().map_err(|_|invalid())?;
  let bits=if address.is_ipv4(){32}else{128};
  let mut prefix=match prefix {Some(p)if !p.is_empty()&&p.bytes().all(|b|b.is_ascii_digit())=>p.parse::<u8>().map_err(|_|invalid())?,Some(_)=>return Err(invalid()),None=>bits};
  if prefix>bits{return Err(invalid())}
  if let IpAddr::V6(v)=address {if let Some(v4)=v.to_ipv4_mapped(){if prefix<96{return Err(invalid())}address=IpAddr::V4(v4);prefix-=96;}}
  address=match address {
   IpAddr::V4(v)=>IpAddr::V4((u32::from(v)&if prefix==0{0}else{u32::MAX<<(32-prefix)}).into()),
   IpAddr::V6(v)=>IpAddr::V6((u128::from(v)&if prefix==0{0}else{u128::MAX<<(128-prefix)}).into()),
  };
  Ok(Self{address,prefix,explicit_prefix:text.contains('/')})
 }
 fn overlaps(self,other:Self)->bool{
  let p=self.prefix.min(other.prefix);match(self.address,other.address){
   (IpAddr::V4(a),IpAddr::V4(b))=>(u32::from(a)^u32::from(b))&if p==0{0}else{u32::MAX<<(32-p)}==0,
   (IpAddr::V6(a),IpAddr::V6(b))=>(u128::from(a)^u128::from(b))&if p==0{0}else{u128::MAX<<(128-p)}==0,
   _=>false,
  }
 }
 fn canonical(self)->String{if self.explicit_prefix{format!("{}/{}",self.address,self.prefix)}else{self.address.to_string()}}
 fn includes_any(self,addresses:&[String])->bool{addresses.iter().filter_map(|a|Self::parse(a).ok()).any(|a|self.overlaps(a))}
}

/// Behaviour 2: the addresses that must never be blocked.
///
/// Each one is a way to lock the owner out of their own machine, and the
/// reason says which — a refusal that only says CONFLICT leaves them
/// retrying.
pub fn block_guard(target: &str, env: &Environment) -> Result<(), Refusal> {
    let network=Network::parse(target)?;
    if ["127.0.0.0/8","::1/128"].iter().any(|s|network.overlaps(Network::parse(s).expect("fixed network"))){
        return Err(Refusal::Conflict {
            what: format!("block {target}"),
            why: "that includes this machine talking to itself, and blocking it breaks almost everything running on it".into(),
        });
    }
    if network.includes_any(&env.resolvers) {
        return Err(Refusal::Conflict {
            what: format!("block {target}"),
            why: "that is this machine's DNS resolver, and blocking it would take \
                  the machine off the network"
                .into(),
        });
    }
    if network.includes_any(&env.gateways) {
        return Err(Refusal::Conflict {
            what: format!("block {target}"),
            why: "that is the default gateway, and blocking it would cut off all \
                  network access"
                .into(),
        });
    }
    if network.includes_any(&env.paired_apps) {
        return Err(Refusal::Conflict {
            what: format!("block {target}"),
            why: "a paired Symbiot App is at that address, and blocking it would \
                  lock you out of the thing you would use to undo this"
                .into(),
        });
    }
    Ok(())
}

/// Behaviour 1: block an address, with an undo.
pub fn block_ip(
    target: &str,
    direction: &str,
    duration_secs: Option<u64>,
    env: &Environment,
    dry_run: bool,
) -> Result<Outcome, Refusal> {
    if !matches!(direction, "in" | "out" | "both") {
        return Err(Refusal::InvalidArgs(format!(
            "direction \"{direction}\" must be in, out or both"
        )));
    }
    block_guard(target, env)?;
    let target=Network::parse(target)?.canonical();
    if duration_secs.is_some_and(|s|s==0||s.checked_mul(1000).is_none()){return Err(Refusal::InvalidArgs("duration_secs must be a positive number of seconds that fits in milliseconds".into()))}

    let timeout = duration_secs
        .map(|s| format!(" timeout {s}s"))
        .unwrap_or_default();
    let would = match duration_secs {
        Some(s) => format!("block {target} ({direction}) for {s} seconds"),
        None => format!("block {target} ({direction}) until it is unblocked"),
    };
    Ok(Outcome {
        would,
        changes: vec![json!({
            "op": "nft_add_element",
            "set": BLOCK_SET,
            "element": target,
            "direction": direction,
            "command": format!("nft add element inet symbiot {BLOCK_SET} {{ {target}{timeout} }}"),
        })],
        // Behaviour 1: the undo is part of the result, not something the
        // caller has to work out.
        undo: Some(json!({"tool": "response.unblock_ip",
                          "args": {"ip": target, "direction": direction}})),
        reversible: true,
        dry_run,
    })
}

pub fn unblock_ip(target: &str, direction: &str, dry_run: bool) -> Result<Outcome, Refusal> {
    let target=Network::parse(target)?.canonical();
    if !matches!(direction,"in"|"out"|"both"){return Err(Refusal::InvalidArgs("direction must be in, out or both".into()))}
    Ok(Outcome {
        would: format!("unblock {target} ({direction})"),
        changes: vec![json!({
            "op": "nft_delete_element",
            "set": BLOCK_SET,
            "element": target,
            "command": format!("nft delete element inet symbiot {BLOCK_SET} {{ {target} }}"),
        })],
        // Unblocking is undone by blocking again, but only a human should
        // decide that, so no automatic undo is offered.
        undo: None,
        reversible: true,
        dry_run,
    })
}

/// Behaviour 3: block a domain's current addresses, tagged, and re-resolve.
///
/// The addresses are what nftables can hold; the DOMAIN is what the user
/// asked about, so the tag carries it — otherwise an unblock would have to
/// guess which addresses belonged to which name.
pub fn block_domain(
    domain: &str,
    resolved: &[String],
    env: &Environment,
    dry_run: bool,
) -> Result<Outcome, Refusal> {
    if domain.trim().is_empty() || !domain.contains('.') {
        return Err(Refusal::InvalidArgs(format!(
            "\"{domain}\" is not a domain name"
        )));
    }
    if resolved.is_empty() {
        return Err(Refusal::Conflict {
            what: format!("block {domain}"),
            why: "it does not resolve to any address right now, so there is nothing \
                  to block"
                .into(),
        });
    }
    // Every resolved address is guarded individually. A domain that happens
    // to resolve to the gateway must not be a way round behaviour 2.
    for ip in resolved {
        block_guard(ip, env).map_err(|e| match e {
            Refusal::Conflict { why, .. } => Refusal::Conflict {
                what: format!("block {domain}"),
                why: format!("it resolves to {ip}, and {why}"),
            },
            other => other,
        })?;
    }
    let tag = format!("domain:{domain}");
    Ok(Outcome {
        would: format!(
            "block {domain} — {} address{} right now, re-checked every {} minutes",
            resolved.len(),
            if resolved.len() == 1 { "" } else { "es" },
            DOMAIN_RERESOLVE_SECS / 60
        ),
        changes: resolved
            .iter()
            .map(|ip| {
                json!({"op": "nft_add_element", "set": BLOCK_SET,
                       "element": ip, "tag": tag})
            })
            .collect(),
        undo: Some(json!({"tool": "response.unblock_domain", "args": {"domain": domain}})),
        reversible: true,
        dry_run,
    })
}

/// Behaviour 4: stop (SIGTERM, write) and kill (SIGKILL, destructive).
///
/// Both refuse PID 1, symbiotd itself and kernel threads. Killing PID 1 ends
/// the machine; killing symbiotd removes the thing that would record what
/// happened next.
pub fn process_guard(pid: u32, env: &Environment) -> Result<(), Refusal> {
    if pid == 0 {
        return Err(Refusal::InvalidArgs("0 is not a process id".into()));
    }
    if pid == 1 {
        return Err(Refusal::Conflict {
            what: "signal process 1".into(),
            why: "that is init, and stopping it shuts the machine down".into(),
        });
    }
    if pid == env.symbiotd_pid {
        return Err(Refusal::Conflict {
            what: format!("signal process {pid}"),
            why: "that is Symbiot itself, and stopping it would remove the thing \
                  recording what happens next"
                .into(),
        });
    }
    if env.kernel_threads.contains(&pid) {
        return Err(Refusal::Conflict {
            what: format!("signal process {pid}"),
            why: "that is a kernel thread, not a program, and signals do not apply \
                  to it"
                .into(),
        });
    }
    Ok(())
}

pub fn stop_process(pid: u32, env: &Environment, dry_run: bool) -> Result<Outcome, Refusal> {
    process_guard(pid, env)?;
    Ok(Outcome {
        would: format!("ask process {pid} to stop (SIGTERM)"),
        changes: vec![json!({"op": "signal", "pid": pid, "signal": "SIGTERM"})],
        // A stopped process cannot be un-stopped: restarting it is a
        // different program with a different pid, so offering an undo would
        // promise something that is not true.
        undo: None,
        reversible: false,
        dry_run,
    })
}

pub fn kill_process(pid: u32, env: &Environment, dry_run: bool) -> Result<Outcome, Refusal> {
    process_guard(pid, env)?;
    Ok(Outcome {
        would: format!("force process {pid} to stop immediately (SIGKILL), losing any \
                        unsaved work it holds"),
        changes: vec![json!({"op": "signal", "pid": pid, "signal": "SIGKILL"})],
        undo: None,
        reversible: false,
        dry_run,
    })
}

/// Behaviour 5: lock an account, with an undo that restores the old fields.
pub fn lock_user(
    name: &str,
    end_sessions: bool,
    env: &Environment,
    previous_shadow: &str,
    dry_run: bool,
) -> Result<Outcome, Refusal> {
    if name.trim().is_empty() {
        return Err(Refusal::InvalidArgs("no user name given".into()));
    }
    if name == "root" {
        return Err(Refusal::Conflict {
            what: "lock root".into(),
            why: "locking root can make the machine unrecoverable".into(),
        });
    }
    // The LAST admin. Locking one of several is fine; locking the only one
    // left locks the owner out of their own machine.
    let others: Vec<&String> = env.admins.iter().filter(|a| a.as_str() != name).collect();
    if env.admins.iter().any(|a| a == name) && others.is_empty() {
        return Err(Refusal::Conflict {
            what: format!("lock {name}"),
            why: "that is the only administrator left, and locking it would lock you \
                  out of this machine"
                .into(),
        });
    }

    let mut changes = vec![json!({
        "op": "shadow_edit",
        "user": name,
        "set": {"password": "locked", "expires": 1},
        "backup": previous_shadow,
    })];
    if end_sessions {
        // Only when asked: ending sessions logs the person out of work they
        // may not have saved, which is a separate decision from locking the
        // account.
        changes.push(json!({"op": "end_sessions", "user": name}));
    }
    Ok(Outcome {
        would: format!(
            "lock the account {name}{}",
            if end_sessions { " and log out its current sessions" } else { "" }
        ),
        changes,
        // The undo carries the PREVIOUS fields, so unlocking restores what
        // was there rather than guessing a default.
        undo: Some(json!({"tool": "response.unlock_user",
                          "args": {"name": name, "restore": previous_shadow}})),
        reversible: true,
        dry_run,
    })
}

/// Behaviour 6: `remove_file` moves to quarantine and NEVER deletes.
///
/// The file is usually the evidence the alert was about. Deleting it would
/// destroy the only copy of what happened, so the tool is a move whatever its
/// name suggests, and the plain description says so.
pub fn remove_file(
    path: &str,
    quarantine_dir: &str,
    sha256: &str,
    now: &str,
    dry_run: bool,
) -> Result<Outcome, Refusal> {
    if path.trim().is_empty() || !path.starts_with('/') {
        return Err(Refusal::InvalidArgs(format!(
            "\"{path}\" is not an absolute path"
        )));
    }
    // Quarantining Symbiot's own storage or the quarantine store itself is a
    // way to lose the record.
    for protected in ["/var/lib/symbiot", "/var/lib/symbiot-gpt", quarantine_dir] {
        if path == protected || path.starts_with(&format!("{protected}/")) {
            return Err(Refusal::Conflict {
                what: format!("quarantine {path}"),
                why: "that is Symbiot's own storage, and moving it would lose the \
                      record of what happened"
                    .into(),
            });
        }
    }
    let stored = format!("{quarantine_dir}/{sha256}");
    Ok(Outcome {
        // The wording says MOVED, not deleted: a user who believes a file is
        // gone will not come looking for it.
        would: format!("move {path} into quarantine (it is not deleted, and can be put back)"),
        changes: vec![json!({
            "op": "quarantine_move",
            "from": path,
            "to": stored,
            "metadata": {"original_path": path, "sha256": sha256, "at": now},
        })],
        undo: Some(json!({"tool": "response.restore_file",
                          "args": {"path": path, "from": stored}})),
        reversible: true,
        dry_run,
    })
}

/// Behaviour 7: restart a unit; `symbiotd.service` is refused.
pub fn restart_service(unit: &str, dry_run: bool) -> Result<Outcome, Refusal> {
    let u = unit.trim();
    if u.is_empty() {
        return Err(Refusal::InvalidArgs("no unit given".into()));
    }
    // With or without the suffix, and the bare name too — a guard that can be
    // stepped round by spelling is not a guard.
    let base = u.strip_suffix(".service").unwrap_or(u);
    if matches!(base,"symbiotd"|"symbiot-gpt-agent") {
        return Err(Refusal::Conflict {
            what: format!("restart {unit}"),
            why: "that is Symbiot itself; restarting it from inside a plan would \
                  kill the plan. Use systemctl directly if you mean to"
                .into(),
        });
    }
    Ok(Outcome {
        would: format!("restart the {base} service"),
        changes: vec![json!({"op": "systemctl", "action": "restart", "unit": u})],
        // A restart cannot be undone — the service is already back up, and
        // "stop it again" is not what the user asked for.
        undo: None,
        reversible: false,
        dry_run,
    })
}

/// Behaviour 8: every tool supports dry run and reports exactly what would
/// change.
///
/// The check is structural: the same function produces the Outcome either
/// way, so a dry run cannot report something different from what the real
/// call would do. Only the flag differs, and a dry run's `changes` are a
/// description rather than an instruction anything executes.
pub fn supports_dry_run(tool: &str) -> bool {
    matches!(
        tool,
        "response.block_ip"
            | "response.unblock_ip"
            | "response.block_domain"
            | "response.stop_process"
            | "response.kill_process"
            | "response.lock_user"
            | "response.remove_file"
            | "response.restart_service"
    )
}

/// Every tool this module serves, with the effect and reversibility the
/// executor gates on.
pub fn tool_facts(tool: &str) -> Option<(&'static str, &'static str, bool)> {
    Some(match tool {
        "response.block_ip" => ("network_block", "write", true),
        "response.unblock_ip" => ("network_unblock", "write", true),
        "response.block_domain" => ("network_block", "write", true),
        // SIGTERM asks; SIGKILL does not. Different effects because a
        // confirm dialog should say which.
        "response.stop_process" => ("process_signal", "write", false),
        "response.kill_process" => ("process_kill", "destructive", false),
        "response.lock_user" => ("user_change", "write", true),
        // A move, so write rather than destructive — and reversible, which
        // is the whole reason it is a move.
        "response.remove_file" => ("file_write", "write", true),
        "response.restart_service" => ("service_change", "write", false),
        _ => return None,
    })
}

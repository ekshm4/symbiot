//! Configuration — `03-agent/01-runtime/config-system`, behaviours 1 and 3
//! (the increment 0 subset: defaults, file read, unknown-key warnings).
//!
//! Behaviours 2 and 5–7 need the module registry and the audit log, and
//! behaviour 4's atomic `config.set` belongs with the tool that calls it.

use std::path::{Path, PathBuf};

/// The default path behaviour 1 names.
pub const DEFAULT_PATH: &str = "/etc/symbiot/symbiotd.toml";

#[derive(Debug, Clone, PartialEq)]
pub struct CaptureConfig {
    pub queue_capacity: usize,
    pub rate_limit_eps: u64,
    pub burst: u64,
    /// redaction behaviour 5: the operator's own patterns.
    ///
    /// Carried as the UNCOMPILED rules, with the compile failures beside them.
    /// `Rules::compile` is the validator and it refuses a bad pattern by name;
    /// dropping those names here would leave a user staring at a pattern that
    /// silently never fires.
    pub custom_redaction: Vec<crate::redact::CustomRule>,
    /// performance-budget behaviour 2: `capture.limits.<source>_eps`, as
    /// `(source, eps)` in the spec's source order. Absent sources keep their
    /// default; an out-of-range value is CLAMPED by `Budgets::set_eps` rather
    /// than ignored, so a config of 10 becomes the 100 minimum instead of
    /// silently leaving 5000 in place.
    pub limits: Vec<(String, u64)>,
    /// `ebpf-network` behaviour 5: loopback is captured only when asked for.
    /// Default false, because on a developer machine loopback is most of the
    /// traffic and it would bury everything else.
    pub include_loopback: bool,
    /// USB/block uevents and sysfs interface monitoring.
    pub device_enabled: bool,
    /// Patterns that did NOT compile, as `(name, why)`. Reported at startup
    /// rather than discarded: a redaction rule that failed to load is a
    /// privacy hole the operator believes is closed.
    pub custom_redaction_errors: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StorageConfig {
    pub path: PathBuf,
    pub events_max_days: u32,
    pub events_max_gb: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ApiConfig {
    pub socket: PathBuf,
    pub max_clients: usize,
}

/// `config-schema.md` §1's `[remote]` — the only table that can open a port.
///
/// Every default is the closed one (P12). `listen` is not meant to be set by
/// hand: `symbiot pair` turns it on, so the port opens because a human paired
/// a machine and not because a file said so.
#[derive(Debug, Clone, PartialEq)]
pub struct RemoteConfig {
    pub listen: bool,
    pub port: u16,
    /// D-018: AI actors acting over a remote connection. Off per Agent, and
    /// turned on only from that Agent's own CLI.
    pub remote_operator: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub capture: CaptureConfig,
    pub storage: StorageConfig,
    pub api: ApiConfig,
    pub remote: RemoteConfig,
    /// Behaviour 3: one warning per unknown top-level key, otherwise ignored.
    pub warnings: Vec<String>,
    /// Which file this came from, or None when every value is a default.
    pub source: Option<PathBuf>,
    /// Behaviour 2: one entry per `[modules.<id>]` table, valid or not.
    pub modules: Vec<ModuleSection>,
}

/// One `[modules.<id>]` table.
///
/// An invalid table disables ONLY its own module (behaviour 2). Rejecting the
/// whole file would let one mistyped module option stop the Agent from
/// starting, which on a remote machine means losing the thing that tells you
/// why.
#[derive(Debug, Clone, PartialEq)]
pub struct ModuleSection {
    pub id: String,
    pub values: serde_json::Value,
    /// `Some(message)` when the table failed its module's `config_schema`.
    /// The message is the validator's, so it names the offending field.
    pub error: Option<String>,
}

/// Behaviour 6: what a change recorded.
///
/// `before` and `after` are REDACTED. An audit log that stores the secret it
/// is recording the change of is a worse leak than the change, because it is
/// kept deliberately and for longer.
#[derive(Debug, Clone, PartialEq)]
pub struct AuditRecord {
    pub actor: String,
    pub section: String,
    pub before: serde_json::Value,
    pub after: serde_json::Value,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            capture: CaptureConfig {
                queue_capacity: 50_000,
                rate_limit_eps: 20_000,
                burst: 50_000,
                            custom_redaction: Vec::new(),
                            limits: Vec::new(),
                            include_loopback: false,
                            device_enabled: true,
                custom_redaction_errors: Vec::new(),
            },
            storage: StorageConfig {
                path: PathBuf::from("/var/lib/symbiot/events.db"),
                events_max_days: 30,
                events_max_gb: 5,
            },
            api: ApiConfig {
                socket: PathBuf::from("/run/symbiot/symbiotd.sock"),
                max_clients: 20,
            },
            remote: RemoteConfig {
                listen: false,
                port: 47443,
                remote_operator: false,
            },
            warnings: Vec::new(),
            source: None,
            modules: Vec::new(),
        }
    }
}

/// The top-level tables this version knows. Anything else is a warning.
const KNOWN_TABLES: [&str; 6] =
    ["capture", "storage", "api", "modules", "enrichment", "remote"];

#[derive(Debug)]
pub enum ConfigError {
    /// The file exists but is not valid TOML. A missing file is NOT an error
    /// (behaviour 1), so it does not appear here.
    Parse { path: PathBuf, message: String },
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::Parse { path, message } => {
                write!(f, "{} is not valid TOML: {message}", path.display())
            }
        }
    }
}

/// Load configuration.
///
/// Behaviour 1: read `/etc/symbiot/symbiotd.toml`, overridable; **a missing
/// file means all defaults** and is not an error. An unreadable or malformed
/// file IS an error — silently falling back to defaults because a file could
/// not be parsed would start the Agent in a configuration nobody chose.
pub fn load(path: Option<&Path>) -> Result<Config, ConfigError> {
    let p = path.map(Path::to_path_buf).unwrap_or_else(|| PathBuf::from(DEFAULT_PATH));
    let text = match std::fs::read_to_string(&p) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Config::default()),
        Err(e) => {
            return Err(ConfigError::Parse { path: p, message: e.to_string() });
        }
    };
    parse(&text, &p)
}

pub fn parse(text: &str, path: &Path) -> Result<Config, ConfigError> {
    let doc: toml::Value = toml::from_str(text).map_err(|e| ConfigError::Parse {
        path: path.to_path_buf(),
        message: e.message().to_string(),
    })?;
    let mut cfg = Config::default();
    cfg.source = Some(path.to_path_buf());

    let table = match doc.as_table() {
        Some(t) => t,
        None => return Ok(cfg),
    };

    for (key, value) in table {
        if !KNOWN_TABLES.contains(&key.as_str()) {
            // Behaviour 3: one warning each, then ignored. Not an error —
            // refusing to start because of a key from a newer version would
            // make a downgrade unrecoverable.
            cfg.warnings.push(format!(
                "unknown top-level key \"{key}\" in {} — ignored",
                path.display()
            ));
            continue;
        }
        match key.as_str() {
            "capture" => {
                if let Some(t) = value.as_table() {
                    if let Some(v) = t.get("queue_capacity").and_then(|v| v.as_integer()) {
                        cfg.capture.queue_capacity = v.max(1) as usize;
                    }
                    if let Some(v) = t.get("rate_limit_eps").and_then(|v| v.as_integer()) {
                        cfg.capture.rate_limit_eps = v.max(1) as u64;
                    }
                    if let Some(v) = t.get("burst").and_then(|v| v.as_integer()) {
                        cfg.capture.burst = v.max(1) as u64;
                    }
                    if let Some(n) = t.get("network").and_then(|n| n.as_table()) {
                        if let Some(v) = n.get("include_loopback").and_then(|v| v.as_bool()) {
                            cfg.capture.include_loopback = v;
                        }
                    }
                    if let Some(v) = t.get("device").and_then(|v|v.get("enabled")).and_then(|v|v.as_bool()) {
                        cfg.capture.device_enabled = v;
                    }
                    // performance-budget behaviour 2.
                    if let Some(l) = t.get("limits").and_then(|l| l.as_table()) {
                        for src in crate::budget::ALL_SOURCES {
                            if let Some(v) =
                                l.get(&src.config_key()).and_then(|v| v.as_integer())
                            {
                                cfg.capture.limits.push((src.as_str().to_string(), v.max(0) as u64));
                            }
                        }
                    }
                    // redaction behaviour 5. Nothing parsed this before, so
                    // `Rules::compile` was a validator nobody called and a
                    // user's custom patterns were never loaded at all — the
                    // config accepted them and the redactor never saw them.
                    if let Some(list) = t
                        .get("redaction")
                        .and_then(|r| r.as_table())
                        .and_then(|r| r.get("custom_patterns"))
                        .and_then(|v| v.as_array())
                    {
                        for item in list {
                            let Some(it) = item.as_table() else { continue };
                            let get = |k: &str| {
                                it.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string()
                            };
                            let rule = crate::redact::CustomRule {
                                name: get("name"),
                                regex: get("regex"),
                                reason: get("reason"),
                            };
                            // Compiled ONE AT A TIME, so one bad pattern does
                            // not take the whole set down with it. The spec's
                            // isolation rule for a bad module section applies
                            // just as much here.
                            match crate::redact::Rules::compile(std::slice::from_ref(&rule)) {
                                Ok(_) => cfg.capture.custom_redaction.push(rule),
                                Err(e) => cfg
                                    .capture
                                    .custom_redaction_errors
                                    .push((rule.name.clone(), e.to_string())),
                            }
                        }
                    }
                }
            }
            "storage" => {
                if let Some(t) = value.as_table() {
                    if let Some(v) = t.get("path").and_then(|v| v.as_str()) {
                        cfg.storage.path = PathBuf::from(v);
                    }
                    if let Some(v) = t.get("events_max_days").and_then(|v| v.as_integer()) {
                        cfg.storage.events_max_days = v.max(0) as u32;
                    }
                    if let Some(v) = t.get("events_max_gb").and_then(|v| v.as_integer()) {
                        cfg.storage.events_max_gb = v.max(0) as u32;
                    }
                }
            }
            "api" => {
                if let Some(t) = value.as_table() {
                    if let Some(v) = t.get("socket").and_then(|v| v.as_str()) {
                        cfg.api.socket = PathBuf::from(v);
                    }
                    if let Some(v) = t.get("max_clients").and_then(|v| v.as_integer()) {
                        cfg.api.max_clients = v.clamp(1, 1000) as usize;
                    }
                }
            }
            "remote" => {
                if let Some(t) = value.as_table() {
                    if let Some(v) = t.get("listen").and_then(|v| v.as_bool()) {
                        cfg.remote.listen = v;
                    }
                    if let Some(v) = t.get("port").and_then(|v| v.as_integer()) {
                        // Clamped rather than refused, the way `max_clients`
                        // is: a port typed as 80 should start the Agent on a
                        // usable one, not stop it from starting at all.
                        cfg.remote.port = v.clamp(1024, 65535) as u16;
                    }
                    if let Some(v) = t.get("remote_operator").and_then(|v| v.as_bool()) {
                        cfg.remote.remote_operator = v;
                    }
                }
            }
            "modules" => {
                // Behaviour 2. Each table is kept whether or not it validates;
                // `schema_for` is supplied later by the module registry, so
                // parsing cannot decide validity on its own and must not
                // silently drop what it cannot check.
                if let Some(t) = value.as_table() {
                    for (id, v) in t {
                        cfg.modules.push(ModuleSection {
                            id: id.clone(),
                            values: toml_to_json(v),
                            error: None,
                        });
                    }
                }
            }
            _ => {}
        }
    }

    Ok(cfg)
}

/// TOML to JSON, so module tables can be validated by the same JSON-schema
/// validator the tool registry uses. One validator, one set of behaviours —
/// a second schema checker here would drift from it.
fn toml_to_json(v: &toml::Value) -> serde_json::Value {
    use serde_json::Value as J;
    match v {
        toml::Value::String(s) => J::String(s.clone()),
        toml::Value::Integer(i) => J::Number((*i).into()),
        toml::Value::Float(f) => serde_json::Number::from_f64(*f)
            .map(J::Number)
            .unwrap_or(J::Null),
        toml::Value::Boolean(b) => J::Bool(*b),
        toml::Value::Datetime(d) => J::String(d.to_string()),
        toml::Value::Array(a) => J::Array(a.iter().map(toml_to_json).collect()),
        toml::Value::Table(t) => {
            J::Object(t.iter().map(|(k, v)| (k.clone(), toml_to_json(v))).collect())
        }
    }
}

impl Config {
    /// Behaviour 2: validate each `[modules.<id>]` against its module's
    /// `config_schema`, failing only that module.
    ///
    /// A module with NO schema is left alone rather than rejected: a module
    /// that declares no configuration is not the same as one whose
    /// configuration is wrong.
    pub fn validate_modules<F>(&mut self, schema_for: F)
    where
        F: Fn(&str) -> Option<serde_json::Value>,
    {
        for m in self.modules.iter_mut() {
            m.error = match schema_for(&m.id) {
                None => None,
                Some(schema) => {
                    crate::registry::validate_args(&schema, &m.values, "/config").err()
                }
            };
        }
    }

    /// The module sections that failed, so startup can say which ones are off
    /// and why. Behaviour 2's "fails only that module" is only useful if
    /// somebody is told.
    pub fn disabled_modules(&self) -> Vec<(&str, &str)> {
        self.modules
            .iter()
            .filter_map(|m| m.error.as_deref().map(|e| (m.id.as_str(), e)))
            .collect()
    }
}

/// Behaviour 7: `config.get` shows a secret-typed field as `"<set>"`.
///
/// The VALUE never leaves the Agent. Returning it so a screen can grey it out
/// would mean the secret crossing the socket, being held in the App's memory
/// and reaching any log that records a response — for no gain, since nothing
/// displays it.
pub fn mask_secrets(values: &serde_json::Value, schema: &serde_json::Value) -> serde_json::Value {
    let mut out = values.clone();
    let Some(props) = schema.get("properties").and_then(|p| p.as_object()) else {
        return out;
    };
    let Some(obj) = out.as_object_mut() else { return out };
    for (field, spec) in props {
        let secret = spec.get("format").and_then(|f| f.as_str()) == Some("secret")
            || spec.get("x-secret").and_then(|b| b.as_bool()) == Some(true);
        if !secret {
            continue;
        }
        // Present and non-null becomes "<set>"; ABSENT stays absent. "<set>"
        // for a field nobody configured would tell an operator a secret
        // exists when none does.
        if obj.get(field).is_some_and(|v| !v.is_null()) {
            obj.insert(field.clone(), serde_json::Value::String("<set>".into()));
        }
    }
    out
}

/// Behaviour 4: write a config atomically.
///
/// Temp file in the SAME directory, fsync, rename. The directory matters:
/// rename is only atomic within a filesystem, and a temp file in /tmp can be
/// on another one. The fsync is what makes the rename meaningful — without it
/// the rename can land before the contents and a crash leaves an empty file
/// where the config used to be.
pub fn write_atomic(path: &Path, text: &str) -> std::io::Result<()> {
    use std::io::Write as _;
    let dir = path.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(dir)?;
    let tmp = dir.join(format!(
        ".{}.tmp{}",
        path.file_name().and_then(|n| n.to_str()).unwrap_or("symbiotd.toml"),
        std::process::id()
    ));
    {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(text.as_bytes())?;
        f.sync_all()?;
    }
    std::fs::rename(&tmp, path)?;
    // The directory entry itself needs syncing, or the rename can be lost
    // even though the file's contents are safe.
    if let Ok(d) = std::fs::File::open(dir) {
        let _ = d.sync_all();
    }
    Ok(())
}

/// What `config.set` did, so the caller knows whether a restart happened.
#[derive(Debug, Clone, PartialEq)]
pub enum SetOutcome {
    /// `reconfigure` accepted the change.
    Reconfigured,
    /// `reconfigure` refused it. Behaviour 5: the change is KEPT on disk and
    /// the module is restarted — the operator asked for this value, and
    /// silently reverting it would leave the file and the running state
    /// disagreeing with no way to tell.
    Restarted { reason: String },
}

/// Behaviour 5 and 6: apply a section change, notify, and audit it.
///
/// `reconfigure` returns `Err(reason)` to mean "I cannot take this live".
pub fn apply_section<R, N>(
    path: &Path,
    section: &str,
    before: &serde_json::Value,
    after: &serde_json::Value,
    schema: &serde_json::Value,
    file_text: &str,
    actor: &str,
    reconfigure: R,
    notify_watchers: N,
) -> std::io::Result<(SetOutcome, AuditRecord)>
where
    R: FnOnce(&serde_json::Value) -> Result<(), String>,
    N: FnOnce(&str, &serde_json::Value),
{
    // Disk first. A watcher told about a value that was never written would
    // describe a config the next restart does not have.
    write_atomic(path, file_text)?;
    notify_watchers(section, after);
    let outcome = match reconfigure(after) {
        Ok(()) => SetOutcome::Reconfigured,
        Err(reason) => SetOutcome::Restarted { reason },
    };
    let audit = AuditRecord {
        actor: actor.to_string(),
        section: section.to_string(),
        before: mask_secrets(before, schema),
        after: mask_secrets(after, schema),
    };
    Ok((outcome, audit))
}

/// Effective settings for the local UI. Never expose storage keys or redaction patterns.
pub fn snapshot(c:&Config)->serde_json::Value {serde_json::json!({"capture":{"queue_capacity":c.capture.queue_capacity,"rate_limit_eps":c.capture.rate_limit_eps,"burst":c.capture.burst,"include_loopback":c.capture.include_loopback,"device":{"enabled":c.capture.device_enabled},"limits":c.capture.limits},"storage":{"path":c.storage.path,"events_max_days":c.storage.events_max_days,"events_max_gb":c.storage.events_max_gb},"api":{"socket":c.api.socket,"max_clients":c.api.max_clients},"remote":{"listen":c.remote.listen,"port":c.remote.port,"remote_operator":c.remote.remote_operator},"source":c.source})}

#[cfg(test)]
mod remote_tests {
    use super::*;

    /// One file per call. Tests run in parallel, and a shared path meant one
    /// test deleting the file another was parsing.
    fn parse(text: &str) -> Config {
        use std::sync::atomic::{AtomicU32, Ordering};
        static N: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!(
            "symbiot-cfg-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("symbiotd.toml");
        std::fs::write(&p, text).unwrap();
        let c = load(Some(&p)).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        c
    }

    #[test]
    fn the_port_is_closed_by_default() {
        // P12, and the trust document's promise: a fresh install "opens no
        // network port". The default must be the closed one even when the
        // table is present.
        let c = parse("[remote]\n");
        assert!(!c.remote.listen);
        assert!(!c.remote.remote_operator);
        assert_eq!(c.remote.port, 47443);
    }

    #[test]
    fn the_remote_table_round_trips() {
        let c = parse("[remote]\nlisten = true\nport = 50000\nremote_operator = true\n");
        assert!(c.remote.listen);
        assert_eq!(c.remote.port, 50000);
        assert!(c.remote.remote_operator);
        assert!(c.warnings.is_empty(), "[remote] is a known table now");
    }

    #[test]
    fn a_privileged_port_is_clamped_rather_than_fatal() {
        // The same rule `max_clients` follows: a typo should leave the Agent
        // running on a usable port, not stop it from starting.
        assert_eq!(parse("[remote]\nport = 80\n").remote.port, 1024);
        assert_eq!(parse("[remote]\nport = 99999\n").remote.port, 65535);
    }

    #[test]
    fn the_snapshot_carries_remote_so_the_app_can_read_it() {
        let c = parse("[remote]\nlisten = true\n");
        let snap = snapshot(&c);
        assert_eq!(snap["remote"]["listen"], true);
        assert_eq!(snap["remote"]["port"], 47443);
        // And nothing secret rides along with it.
        assert!(snap["remote"].get("key").is_none());
    }
}

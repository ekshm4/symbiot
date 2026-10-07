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

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub capture: CaptureConfig,
    pub storage: StorageConfig,
    pub api: ApiConfig,
    /// Behaviour 3: one warning per unknown top-level key, otherwise ignored.
    pub warnings: Vec<String>,
    /// Which file this came from, or None when every value is a default.
    pub source: Option<PathBuf>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            capture: CaptureConfig {
                queue_capacity: 50_000,
                rate_limit_eps: 20_000,
                burst: 50_000,
                            custom_redaction: Vec::new(),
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
            warnings: Vec::new(),
            source: None,
        }
    }
}

/// The top-level tables this version knows. Anything else is a warning.
const KNOWN_TABLES: [&str; 4] = ["capture", "storage", "api", "modules"];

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
            // `modules` is validated per module against its own config_schema,
            // which is behaviour 2 and not in increment 0. Accepted and left
            // alone rather than warned about.
            _ => {}
        }
    }

    Ok(cfg)
}

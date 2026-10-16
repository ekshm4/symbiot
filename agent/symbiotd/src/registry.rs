//! Tool registry — `03-agent/12-tool-api/tool-registry`, behaviours 1, 2, 3
//! and 5 (4 is the `--export-tools` flag, which belongs with the CLI).

use serde_json::Value;
use std::collections::BTreeMap;

/// The actor types `action-schema.md` §4 defines.
pub const ACTOR_TYPES: [&str; 9] = [
    "human", "copilot", "operator", "coding_agent", "rule", "module",
    "remote_human", "remote_operator", "system",
];

/// `action-schema.md` §3's fixed category set.
pub const ACTION_CATEGORIES: [&str; 18] = [
    "read", "file_write", "file_delete", "process_signal", "process_kill",
    "network_block", "network_unblock", "firewall_change", "package_change",
    "service_change", "user_change", "device_change", "policy_change",
    "config_change", "model_change", "capture_change", "shell_exec", "kill_switch",
];

/// Behaviour 3: a descriptor that fails validation disables that tool, with the
/// reason, rather than being served to clients.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisabledTool {
    pub name: String,
    pub reason: String,
}

pub struct ToolRegistry {
    /// Stable-sorted by name (behaviour 5), which BTreeMap gives for free.
    tools: BTreeMap<String, Value>,
    disabled: Vec<DisabledTool>,
}

const REQUIRED_FIELDS: [&str; 15] = [
    "name", "title", "description", "technical", "input_schema", "output_schema",
    "effect", "category", "reversible", "idempotent", "timeout_ms", "actors",
    "remote", "dry_run", "since",
];

/// Validate one descriptor against `tool-schema.md` §1.
pub fn validate_descriptor(d: &Value) -> Result<(), String> {
    let obj = d.as_object().ok_or("descriptor is not an object")?;
    for f in REQUIRED_FIELDS {
        if !obj.contains_key(f) {
            return Err(format!("missing required field \"{f}\""));
        }
    }
    let name = d["name"].as_str().ok_or("name is not a string")?;
    if !name.contains('.') {
        return Err(format!("name \"{name}\" is not <namespace>.<verb_object>"));
    }
    match d["effect"].as_str() {
        Some("read") | Some("write") | Some("destructive") => {}
        other => return Err(format!("effect {other:?} is not read|write|destructive")),
    }
    let cat = d["category"].as_str().unwrap_or("");
    if !ACTION_CATEGORIES.contains(&cat) {
        return Err(format!(
            "category \"{cat}\" is not in action-schema.md §3's fixed set"
        ));
    }
    let actors = d["actors"].as_array().ok_or("actors is not an array")?;
    if actors.is_empty() {
        return Err("actors is empty, so no one could ever call it".into());
    }
    for a in actors {
        let s = a.as_str().unwrap_or("");
        if !ACTOR_TYPES.contains(&s) {
            return Err(format!("actor \"{s}\" is not an action-schema.md §4 type"));
        }
    }
    let t = d["timeout_ms"].as_i64().ok_or("timeout_ms is not an integer")?;
    if !(1..=600_000).contains(&t) {
        return Err(format!("timeout_ms {t} is outside 1..600000"));
    }
    // tool-schema.md §1: "if reversible write" there must be an undo tool.
    if d["reversible"].as_bool() == Some(true) && d["effect"].as_str() != Some("read")
        && d.get("undo_tool").and_then(|u| u.as_str()).is_none()
    {
        return Err("a reversible write must name an undo_tool".into());
    }
    for schema_field in ["input_schema", "output_schema"] {
        let s = &d[schema_field];
        if !s.is_object() {
            return Err(format!("{schema_field} is not an object"));
        }
        check_supported_schema(s).map_err(|e| format!("{schema_field}: {e}"))?;
    }
    Ok(())
}

/// The JSON Schema keywords the built-in validator understands.
///
/// `args` validation (behaviour 2) is specified as draft 2020-12. This Agent
/// implements the SUBSET the shipped descriptors use, and
/// `check_supported_schema` **refuses a schema using anything else** at startup
/// rather than ignoring it. That matters: a validator that silently skips a
/// keyword it does not know would report `ok` for args it never checked, which
/// is worse than not validating at all because it looks like it did.
const SUPPORTED_KEYWORDS: [&str; 14] = [
    "$schema", "type", "properties", "required", "additionalProperties",
    "items", "minItems", "maxItems", "enum", "minLength", "maxLength", "minimum", "maximum", "description",
];

pub fn check_supported_schema(schema: &Value) -> Result<(), String> {
    let obj = match schema.as_object() {
        Some(o) => o,
        None => return Ok(()),
    };
    for k in obj.keys() {
        if !SUPPORTED_KEYWORDS.contains(&k.as_str()) {
            return Err(format!(
                "keyword \"{k}\" is not supported by this Agent's validator; \
                 add it to SUPPORTED_KEYWORDS and implement it rather than \
                 leaving args unchecked"
            ));
        }
    }
    if let Some(props) = obj.get("properties").and_then(|p| p.as_object()) {
        for (name, sub) in props {
            check_supported_schema(sub).map_err(|e| format!("properties.{name}: {e}"))?;
        }
    }
    if let Some(items) = obj.get("items") {
        check_supported_schema(items).map_err(|e| format!("items: {e}"))?;
    }
    Ok(())
}

/// Behaviour 2: validate `args`, returning the **JSON pointer of the first
/// error**, so a caller is told where the problem is and not merely that there
/// is one.
pub fn validate_args(schema: &Value, args: &Value, pointer: &str) -> Result<(), String> {
    let obj = match schema.as_object() {
        Some(o) => o,
        None => return Ok(()),
    };

    if let Some(ty) = obj.get("type").and_then(|t| t.as_str()) {
        let ok = match ty {
            "object" => args.is_object(),
            "array" => args.is_array(),
            "string" => args.is_string(),
            "integer" => args.is_i64() || args.is_u64(),
            "number" => args.is_number(),
            "boolean" => args.is_boolean(),
            "null" => args.is_null(),
            _ => true,
        };
        if !ok {
            return Err(format!("{} is not of type {ty}", ptr(pointer)));
        }
    }

    if let Some(allowed) = obj.get("enum").and_then(|e| e.as_array()) {
        if !allowed.contains(args) {
            return Err(format!("{} is not one of the allowed values", ptr(pointer)));
        }
    }

    if let Some(s) = args.as_str() {
        if let Some(min) = obj.get("minLength").and_then(|v| v.as_u64()) {
            if (s.chars().count() as u64) < min {
                return Err(format!("{} is shorter than {min}", ptr(pointer)));
            }
        }
        if let Some(max) = obj.get("maxLength").and_then(|v| v.as_u64()) {
            if (s.chars().count() as u64) > max {
                return Err(format!("{} is longer than {max}", ptr(pointer)));
            }
        }
    }

    if let Some(n) = args.as_f64() {
        if let Some(min) = obj.get("minimum").and_then(|v| v.as_f64()) {
            if n < min {
                return Err(format!("{} is below the minimum {min}", ptr(pointer)));
            }
        }
        if let Some(max) = obj.get("maximum").and_then(|v| v.as_f64()) {
            if n > max {
                return Err(format!("{} is above the maximum {max}", ptr(pointer)));
            }
        }
    }

    if let Some(map) = args.as_object() {
        // `required` first, so a missing field is reported before an unexpected
        // one — it is the more likely mistake and the more useful message.
        if let Some(req) = obj.get("required").and_then(|r| r.as_array()) {
            for r in req {
                let key = r.as_str().unwrap_or("");
                if !map.contains_key(key) {
                    return Err(format!("{}/{key} is required", pointer));
                }
            }
        }
        let props = obj.get("properties").and_then(|p| p.as_object());
        if obj.get("additionalProperties") == Some(&Value::Bool(false)) {
            for key in map.keys() {
                let known = props.map_or(false, |p| p.contains_key(key));
                if !known {
                    return Err(format!("{}/{key} is not an allowed property", pointer));
                }
            }
        }
        if let Some(props) = props {
            // Deterministic order, so the "first error" is stable across runs.
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            for key in keys {
                if let Some(sub) = props.get(key) {
                    validate_args(sub, &map[key], &format!("{pointer}/{key}"))?;
                }
            }
        }
    }

    if let Some(arr)=args.as_array(){if let Some(n)=obj.get("minItems").and_then(Value::as_u64){if (arr.len() as u64)<n{return Err(format!("{} has fewer than {n} items",ptr(pointer)));}}if let Some(n)=obj.get("maxItems").and_then(Value::as_u64){if (arr.len() as u64)>n{return Err(format!("{} has more than {n} items",ptr(pointer)));}}}
    if let (Some(arr), Some(items)) = (args.as_array(), obj.get("items")) {
        for (i, v) in arr.iter().enumerate() {
            validate_args(items, v, &format!("{pointer}/{i}"))?;
        }
    }

    Ok(())
}

fn ptr(p: &str) -> String {
    if p.is_empty() { "the argument object".to_string() } else { p.to_string() }
}

impl ToolRegistry {
    /// Build a registry, validating every descriptor (behaviour 3).
    pub fn new(descriptors: Vec<Value>) -> Self {
        let mut tools = BTreeMap::new();
        let mut disabled = Vec::new();
        for d in descriptors {
            let name = d["name"].as_str().unwrap_or("<unnamed>").to_string();
            match validate_descriptor(&d) {
                Ok(()) => {
                    tools.insert(name, d);
                }
                Err(reason) => disabled.push(DisabledTool { name, reason }),
            }
        }
        Self { tools, disabled }
    }

    /// Behaviour 3: the tools that were refused, for the `agent/error` events
    /// the runtime emits.
    pub fn disabled(&self) -> &[DisabledTool] {
        &self.disabled
    }

    pub fn get(&self, name: &str) -> Option<&Value> {
        self.tools.get(name)
    }

    pub fn len(&self) -> usize {
        self.tools.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tools.is_empty()
    }

    /// Behaviour 1: filtered by the declared actor and each tool's
    /// `actors`/`remote`; behaviour 5: stable-sorted by name.
    pub fn list(&self, actor: Option<&str>, remote: bool) -> Vec<Value> {
        self.tools
            .values()
            .filter(|d| {
                if remote && d["remote"].as_bool() != Some(true) {
                    return false;
                }
                match actor {
                    None => true,
                    Some(a) => d["actors"]
                        .as_array()
                        .map_or(false, |l| l.iter().any(|x| x.as_str() == Some(a))),
                }
            })
            .cloned()
            .collect()
    }
}

//! The App's AI engine — `02-backend/02-ai-engine`.
//!
//! P3: AI proposes, the human acts. Nothing in here executes anything; the
//! runtime turns a model's write intentions into a plan for the confirm
//! dialog.

pub mod guard;
pub mod injection;
pub mod provider;
pub mod router;
pub mod runtime;
pub mod copilot;
pub mod explain;
pub mod adapter;
pub mod service;

/// The adapter validates tool arguments with the SAME validator the Agent's
/// registry uses, re-implemented here only because the Agent is a separate
/// crate. Two different validators would mean a call the App accepted and the
/// Agent refused, or worse the other way round.
pub fn adapter_validate(schema: &serde_json::Value, args: &serde_json::Value) -> Result<(), String> {
    validate_args(schema, args, "")
}

/// A subset of JSON Schema matching `agent/symbiotd/src/registry.rs`.
fn validate_args(schema: &serde_json::Value, args: &serde_json::Value, pointer: &str) -> Result<(), String> {
    use serde_json::Value;
    let Some(obj) = schema.as_object() else { return Ok(()) };
    let at = |p: &str| if p.is_empty() { "the argument object".to_string() } else { p.to_string() };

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
            return Err(format!("{} is not of type {ty}", at(pointer)));
        }
    }
    if let Some(allowed) = obj.get("enum").and_then(|e| e.as_array()) {
        if !allowed.contains(args) {
            return Err(format!("{} is not one of the allowed values", at(pointer)));
        }
    }
    if let Some(s) = args.as_str() {
        if let Some(min) = obj.get("minLength").and_then(|v| v.as_u64()) {
            if (s.chars().count() as u64) < min {
                return Err(format!("{} is shorter than {min}", at(pointer)));
            }
        }
        if let Some(max) = obj.get("maxLength").and_then(|v| v.as_u64()) {
            if (s.chars().count() as u64) > max {
                return Err(format!("{} is longer than {max}", at(pointer)));
            }
        }
    }
    if let Some(n) = args.as_f64() {
        if let Some(min) = obj.get("minimum").and_then(|v| v.as_f64()) {
            if n < min {
                return Err(format!("{} is below the minimum {min}", at(pointer)));
            }
        }
        if let Some(max) = obj.get("maximum").and_then(|v| v.as_f64()) {
            if n > max {
                return Err(format!("{} is above the maximum {max}", at(pointer)));
            }
        }
    }
    if let Some(map) = args.as_object() {
        if let Some(req) = obj.get("required").and_then(|r| r.as_array()) {
            for r in req {
                let key = r.as_str().unwrap_or("");
                if !map.contains_key(key) {
                    return Err(format!("{pointer}/{key} is required"));
                }
            }
        }
        let props = obj.get("properties").and_then(|p| p.as_object());
        if obj.get("additionalProperties") == Some(&Value::Bool(false)) {
            for key in map.keys() {
                if !props.map_or(false, |p| p.contains_key(key)) {
                    return Err(format!("{pointer}/{key} is not an allowed property"));
                }
            }
        }
        if let Some(props) = props {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            for key in keys {
                if let Some(sub) = props.get(key) {
                    validate_args(sub, &map[key], &format!("{pointer}/{key}"))?;
                }
            }
        }
    }
    if let (Some(arr), Some(items)) = (args.as_array(), obj.get("items")) {
        for (i, v) in arr.iter().enumerate() {
            validate_args(items, v, &format!("{pointer}/{i}"))?;
        }
    }
    Ok(())
}

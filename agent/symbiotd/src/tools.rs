//! The descriptors this Agent actually ships — `03-agent/12-tool-api`.
//!
//! The registry was built and tested before anything fed it: every caller
//! passed `Vec::new()`, so a client calling `tools.list` got an empty list and
//! no tool was reachable at all. This is the list.
//!
//! Every descriptor here carries all fifteen `tool-schema.md` §1 fields, so
//! `validate_descriptor` accepts it. A missing field disables the tool WITH a
//! reason instead of failing loudly, which is exactly the kind of silence the
//! registry's behaviour 3 exists to surface — `shipped()` is therefore checked
//! by a test that asserts nothing is disabled.

use serde_json::{json, Value};

/// Every actor type allowed to read. `rule`, `module` and `system` are
/// internal callers and do not go through the socket.
const READERS: [&str; 6] = [
    "human", "remote_human", "copilot", "operator", "coding_agent", "remote_operator",
];

fn read_tool(
    name: &str,
    title: &str,
    description: &str,
    technical: &str,
    input_schema: Value,
    output_schema: Value,
) -> Value {
    json!({
        "name": name,
        "title": title,
        "description": description,
        "technical": technical,
        "input_schema": input_schema,
        "output_schema": output_schema,
        "effect": "read",
        "category": "read",
        "reversible": true,
        "idempotent": true,
        "timeout_ms": 5_000,
        "actors": READERS,
        "remote": true,
        "dry_run": false,
        "since": "0.1.0",
    })
}

fn obj(props: Value, required: Value) -> Value {
    json!({"type": "object", "properties": props,
           "required": required, "additionalProperties": false})
}

pub fn shipped() -> Vec<Value> {
    vec![
        read_tool(
            "system.modules",
            "Module status",
            "Shows which parts of Symbiot are running.",
            "Returns the `modules` array from system.status.",
            obj(json!({}), json!([])),
            obj(json!({"modules": {"type": "array"}}), json!(["modules"])),
        ),
        read_tool(
            "config.get",
            "Read configuration",
            "Shows one section of Symbiot's settings.",
            "Returns the effective values for a config section.",
            obj(json!({"section": {"type": "string", "maxLength": 64}}), json!(["section"])),
            obj(
                json!({"section": {"type": "string"}, "values": {"type": "object"}}),
                json!(["section", "values"]),
            ),
        ),
        read_tool(
            "destinations.list",
            "Known destinations",
            "Lists the places this machine has connected to, newest first.",
            "known-destinations-cache behaviour 7. Filters: since, verdict, \
             process, country. The limit is clamped server-side.",
            obj(
                json!({
                    "since": {"type": "string", "maxLength": 40},
                    "verdict": {"type": "string", "enum": ["ok", "watch", "flagged"]},
                    "process": {"type": "string", "maxLength": 4096},
                    "country": {"type": "string", "minLength": 2, "maxLength": 2},
                    "limit": {"type": "integer", "minimum": 1, "maximum": 1000},
                }),
                json!([]),
            ),
            obj(json!({"items": {"type": "array"}}), json!(["items"])),
        ),
        read_tool(
            "destinations.get",
            "One destination",
            "Shows everything known about one destination.",
            "known-destinations-cache behaviour 7. `ip` is looked up through \
             the same key function the cache stores under, so a private \
             address resolves to its aggregate.",
            obj(json!({"ip": {"type": "string", "minLength": 2, "maxLength": 64}}), json!(["ip"])),
            obj(json!({"destination": {"type": "object"}}), json!(["destination"])),
        ),
        read_tool(
            "network.process_rollup",
            "Network activity by program",
            "Shows each program's network activity, busiest first.",
            "process-network-rollup behaviour 4. Filter by pid (with \
             start_ms, since pids are reused) or exe_hash.",
            obj(
                json!({
                    "pid": {"type": "integer", "minimum": 1, "maximum": 4194304},
                    "start_ms": {"type": "integer", "minimum": 0},
                    "exe_hash": {"type": "string", "maxLength": 128},
                    "window_min": {"type": "integer", "minimum": 1, "maximum": 1440},
                }),
                json!([]),
            ),
            obj(json!({"items": {"type": "array"}}), json!(["items"])),
        ),
        read_tool(
            "network.process_destinations",
            "A program's destinations",
            "Shows the places one program has connected to, with verdicts.",
            "process-network-rollup behaviour 4.",
            obj(
                json!({
                    "pid": {"type": "integer", "minimum": 1, "maximum": 4194304},
                    "start_ms": {"type": "integer", "minimum": 0},
                    "exe_hash": {"type": "string", "maxLength": 128},
                }),
                json!([]),
            ),
            obj(json!({"items": {"type": "array"}}), json!(["items"])),
        ),
        read_tool(
            "system_map.get_process_tree",
            "Running programs",
            "Shows every program running on this machine, as a tree.",
            "services-tree's source. CPU is the LIFETIME AVERAGE (ps's \
             %CPU), which `cpu_basis` states, because one read of \
             /proc cannot produce an instantaneous sample. No alerts: \
             there is no detector in v1.",
            obj(json!({}), json!([])),
            obj(
                json!({
                    "items": {"type": "array"},
                    "process_count": {"type": "integer"},
                    "cpu_basis": {"type": "string"},
                }),
                json!(["items"]),
            ),
        ),
    ]
}

/// The shipped set first, then any descriptors installed on disk. Starting
/// from `shipped()` is the difference between an Agent that serves its tools
/// and one that serves an empty `tools.list` because nothing was installed.
pub fn load() -> Vec<Value> {
    let mut out = shipped();
    let shipped = out.len();
    for dir in ["/usr/share/symbiot/tools", "tools/fixtures/tools"] {
        if let Ok(rd) = std::fs::read_dir(dir) {
            let mut paths: Vec<_> = rd.flatten().map(|e| e.path()).collect();
            paths.sort();
            for p in paths {
                if p.extension().and_then(|s| s.to_str()) != Some("json") {
                    continue;
                }
                if let Ok(t) = std::fs::read_to_string(&p) {
                    if let Ok(v) = serde_json::from_str(&t) {
                        out.push(v);
                    }
                }
            }
            if out.len() > shipped {
                break;
            }
        }
    }
    out
}

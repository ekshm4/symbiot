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

/// A write descriptor.
///
/// `effect` is what `toolapi` reads to refuse the call without a plan, and
/// `writeapi::write_facts` is what the planner reads to gate it. The two must
/// agree about every tool, and `write_effects_match_the_planner` asserts they
/// do — a tool declared `write` here and `destructive` there would be gated
/// one way and refused another.
fn write_tool(
    name: &str,
    title: &str,
    description: &str,
    technical: &str,
    // One of `action-schema.md` §3's FIXED set. The registry disables a tool
    // whose category is not in it, which is what caught the two I invented.
    category: &str,
    effect: &str,
    // The tool that undoes this one. The registry refuses a reversible write
    // without it, which is the right refusal: "reversible" with no named undo
    // is a promise with nothing behind it.
    undo_tool: &str,
    input_schema: Value,
) -> Value {
    json!({
        "name": name,
        "title": title,
        "description": description,
        "technical": technical,
        "input_schema": input_schema,
        "output_schema": obj(json!({"applied": {"type": "boolean"}}), json!([])),
        "effect": effect,
        "category": category,
        "reversible": !undo_tool.is_empty(),
        "undo_tool": undo_tool,
        // A verdict set twice is the same verdict; a block applied twice is
        // the same block. Both are idempotent, which is what lets a client
        // retry a call whose reply it never saw.
        "idempotent": true,
        "timeout_ms": 5_000,
        // Only a human may ask for a write over the socket. An operator or a
        // coding agent CAN, but `actor_gate` makes it confirm, and
        // `Plan::confirm` then refuses them the confirmation — so the
        // narrower list here is the honest one.
        "actors": ["human", "remote_human", "operator", "coding_agent"],
        "remote": true,
        // From the planner's own table, so the descriptor and the planner
        // cannot disagree about whether a preview is possible.
        "dry_run": crate::writeapi::write_facts(name)
            .map(|f| f.supports_dry_run)
            .unwrap_or(false),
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
        // ---- writes. Each one needs a plan; see `writeapi`.
        write_tool(
            "destinations.set_verdict",
            "Set a destination's verdict",
            "Marks a place this machine talks to as fine, worth watching, or a problem.",
            "destination-cache. The verdict is a note on the cache, not a \
             firewall change: it changes what Symbiot SHOWS, not what the \
             machine does. Undone by setting the previous verdict back, which \
             the result carries.",
            "policy_change",
            "write",
            // Itself, with the previous verdict — which the result carries,
            // so the undo restores what was there and not a default.
            "destinations.set_verdict",
            obj(
                json!({
                    "ip": {"type": "string", "maxLength": 64},
                    "verdict": {"type": "string", "enum": ["ok", "watch", "flagged"]},
                }),
                json!(["ip", "verdict"]),
            ),
        ),
        write_tool(
            "response.block_ip",
            "Block an address",
            "Stops this machine talking to an address.",
            "response-tools behaviour 1. DESTRUCTIVE, so it is `confirm` under \
             every profile including a custom one. Refuses loopback, this \
             machine's resolver, the default gateway and a paired App's \
             address — each of those is a way to lock the owner out. The \
             result reports whether the rule was APPLIED: computing the nft \
             change set needs no privilege, running it does.",
            "network_block",
            "destructive",
            "response.unblock_ip",
            obj(
                json!({
                    "ip": {"type": "string", "maxLength": 64},
                    "direction": {"type": "string", "enum": ["in", "out", "both"]},
                    "duration_secs": {"type": "integer", "minimum": 1, "maximum": 2_592_000},
                }),
                json!(["ip"]),
            ),
        ),
        write_tool(
            "capture.pause",
            "Pause recording",
            "Stops recording what this machine does.",
            "capture-core. `capture_change`, which the default profile \
             (routine-maintenance) DENIES — nothing stops the watching \
             without the user switching profile deliberately. The pause flag \
             is shared with the event queue, so a paused Agent both reports \
             paused and stops emitting; it used to be two flags that could \
             disagree.",
            "capture_change",
            "write",
            "capture.resume",
            obj(json!({}), json!([])),
        ),
        write_tool(
            "capture.resume",
            "Resume recording",
            "Starts recording what this machine does again.",
            "capture-core. Also `capture_change`: a one-way gate would let \
             something pause capture with nothing able to put it back.",
            "capture_change",
            "write",
            "capture.pause",
            obj(json!({}), json!([])),
        ),
        read_tool(
            "rules.list",
            "Detection rules",
            "Shows the rules that decide what becomes an alert.",
            "rules-engine behaviour 1. Rules that FAILED to load are listed \
             beside the working ones with their error, because a file that \
             half-loads is the worst outcome: the Agent starts, the list \
             looks normal, and the rule the user relied on is not there. The \
             `match` condition is not serialised — a nested boolean tree \
             teaches nobody anything, and the rule's own plain summary is \
             what a reader needs.",
            obj(json!({}), json!([])),
            obj(
                json!({
                    "items": {"type": "array"},
                    "enabled": {"type": "integer"},
                    "disabled": {"type": "integer"},
                }),
                json!(["items"]),
            ),
        ),
        read_tool(
            "pairing.list_clients",
            "Paired devices",
            "Shows the devices that have been paired with this machine.",
            "auth-and-pairing behaviour 5. The list is held IN MEMORY in this \
             build, so it does not survive a restart — and nothing can pair \
             yet in the first place, because remote access needs TLS this \
             build does not have. An empty list is therefore the truth, not a \
             failure to read.",
            obj(json!({}), json!([])),
            obj(json!({"items": {"type": "array"}}), json!(["items"])),
        ),
        write_tool(
            "pairing.revoke_client",
            "Revoke a device",
            "Takes away a paired device's access to this machine.",
            "auth-and-pairing behaviour 5. DESTRUCTIVE and NOT reversible: \
             revocation removes the client from the trusted map rather than \
             flagging it, because a flag is something a later code path can \
             forget to check. Re-pairing means a new code, typed on this \
             machine, by someone with root.",
            "device_change",
            "destructive",
            // No undo tool: see above. `write_tool` reads `reversible` from
            // this being empty, so the two cannot disagree.
            "",
            obj(
                json!({"client_id": {"type": "string", "maxLength": 128}}),
                json!(["client_id"]),
            ),
        ),
        write_tool(
            "response.unblock_ip",
            "Unblock an address",
            "Lets this machine talk to an address again.",
            "response-tools behaviour 1's undo.",
            "network_unblock",
            "write",
            "response.block_ip",
            obj(
                json!({
                    "ip": {"type": "string", "maxLength": 64},
                    "direction": {"type": "string", "enum": ["in", "out", "both"]},
                }),
                json!(["ip"]),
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

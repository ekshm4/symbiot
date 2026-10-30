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
    "human",
    "remote_human",
    "copilot",
    "operator",
    "coding_agent",
    "remote_operator",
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
    let mut shipped = vec![
        read_tool("lookups.list", "Named lookup lists", "Lists the saved named lists available to live rules and replay.", "Returns list names, kinds, counts, and a generation digest without exposing list values.", obj(json!({}), json!([])), obj(json!({"revision":{"type":"integer"},"digest":{"type":"string"},"lists":{"type":"array"},"revisions":{"type":"array"},"available":{"type":"boolean"},"error":{"type":["string","null"]}}), json!(["revision","digest","lists","available","error"]))),
        read_tool("rules.replay", "Replay recent events", "Replay a bounded sample of retained events against the active rules without changing alerts.", "Uses a temporary alert accumulator and returns a deterministic summary. No production alert, audit, or event state is written.", obj(json!({"limit":{"type":"integer","minimum":1,"maximum":200},"list_revision":{"type":"integer","minimum":0}}), json!([])), obj(json!({"run_id":{"type":"string"},"event_count":{"type":"integer"},"generated_alert_count":{"type":"integer"},"evaluated_rule_count":{"type":"integer"},"list_rule_count":{"type":"integer"},"list_generation_digest":{"type":["string","null"]},"list_revision":{"type":"integer"},"list_evaluation":{"type":"string"},"correlation_rule_count":{"type":"integer"},"correlation_evaluation":{"type":"string"},"correlation_skipped_event_count":{"type":"integer"},"input_truncated":{"type":"boolean"},"output_truncated":{"type":"boolean"},"alerts":{"type":"array"},"content_matches":{"type":"object"}}), json!(["run_id","event_count","generated_alert_count","evaluated_rule_count","list_rule_count","list_evaluation","alerts","content_matches"]))),
        read_tool("content.status", "Offline content status", "Shows the active local IOC and vulnerability generations and their trust states.", "Returns metadata for each content kind; unverified imports never become trusted by default.", obj(json!({}), json!([])), obj(json!({"available":{"type":"boolean"},"verification_available":{"type":"boolean"},"generations":{"type":"object"},"kind":{"type":"string"},"generation":{"type":"string"},"trust":{"type":"string"}}), json!(["available","verification_available","generations"]))),
        read_tool("docker.status", "Docker inventory status", "Shows the last bounded local Docker inventory and event watcher health.", "Local Docker socket only; no daemon means unavailable, not empty.", obj(json!({}),json!([])), obj(json!({"available":{"type":"boolean"},"uncertain":{"type":"boolean"},"daemon_available":{"type":"boolean"},"count":{"type":"integer"},"continuous_watching":{"type":"boolean"},"watcher_error":{"type":["string","null"]}}),json!(["available","uncertain","daemon_available","continuous_watching"]))),
        read_tool("file.baseline.status", "File baseline status", "Shows the last bounded local file inventory and inotify watcher health.", "Metadata only; the recursive watcher reports active, uncertain, or unavailable status.", obj(json!({}),json!([])), obj(json!({"available":{"type":"boolean"},"uncertain":{"type":"boolean"},"continuous_watching":{"type":"boolean"},"root_count":{"type":"integer"},"counts":{"type":"object"},"watcher_error":{"type":["string","null"]}}),json!(["available","uncertain","continuous_watching"]))),
        read_tool("assessment.status", "Assessment coverage", "Reports assessment availability, freshness, and incomplete evidence.", "Unsupported or incomplete checks remain unknown and never count as passing.", obj(json!({}), json!([])), obj(json!({"available":{"type":"boolean"},"status":{"type":"string"},"checks":{"type":"array"},"vulnerability_content":{"type":"object"}}), json!(["available","status","checks","vulnerability_content"]))),
        read_tool("config_check.preview", "Preview Linux configuration", "Read the built-in bounded Linux configuration subset.", "Read-only and partial; check outcomes do not establish a full Config Check score or a passing assessment.", obj(json!({}), json!([])), obj(json!({"policy_id":{"type":"string"},"checks":{"type":"array"},"coverage":{"type":"string"},"counts_as_pass":{"type":"boolean"}}), json!(["policy_id","checks","coverage","counts_as_pass"]))),
        read_tool("config_check.runs.list", "Saved configuration previews", "Lists up to thirty saved bounded Linux configuration previews for this Agent.", "Every saved preview remains partial and non-passing; no raw setting values are returned.", obj(json!({}), json!([])), obj(json!({"runs":{"type":"array"}}), json!(["runs"]))),
        read_tool("vulnerability.preview", "Preview known package vulnerabilities", "Compare the latest complete local Debian-family package inventory with an imported offline vulnerability feed.", "Read-only, bounded, and provenance-labelled. Matches are evidence; an empty preview never counts as a passing check.", obj(json!({}), json!([])), obj(json!({"available":{"type":"boolean"},"generation":{"type":"string"},"trust":{"type":"string"},"findings":{"type":"array"},"coverage":{"type":"string"},"counts_as_pass":{"type":"boolean"}}), json!(["available","findings","coverage","counts_as_pass"]))),
        read_tool("vulnerability.evaluations.list", "Vulnerability reviews", "Lists saved offline package-advisory evaluations.", "Read-only listing; incomplete or interrupted reviews never pass.", obj(json!({}),json!([])), obj(json!({"evaluations":{"type":"array"}}),json!(["evaluations"]))),
        read_tool("vulnerability.evaluations.get", "Vulnerability review progress", "Resumes one saved offline evaluation and returns its bounded findings.", "May advance a queued or interrupted evaluation; matching is read-only against pinned evidence and cannot grant a passing check.", obj(json!({"id":{"type":"string","maxLength":128}}),json!(["id"])), obj(json!({"evaluation":{"type":"object"}}),json!(["evaluation"]))),
        read_tool("assessment.jobs.list", "Scan jobs", "Lists recent bounded inventory review jobs.", "Returns persisted scan-job state and progress.", obj(json!({}), json!([])), obj(json!({"jobs":{"type":"array"}}), json!(["jobs"]))),
        read_tool("assessment.jobs.get", "Scan job progress", "Reads one persisted inventory review job.", "Returns a bounded job snapshot and advances at most one batch.", obj(json!({"id":{"type":"string","maxLength":128}}), json!(["id"])), obj(json!({"job":{"type":"object"}}), json!(["job"]))),
        read_tool(
            "system.modules",
            "Module status",
            "Shows which parts of Symbiot are running.",
            "Returns the `modules` array from system.status.",
            obj(json!({}), json!([])),
            obj(json!({"modules": {"type": "array"}}), json!(["modules"])),
        ),
        read_tool("config.preview", "Preview configuration changes", "Validates a generation-bound configuration diff.", "Read-only; does not write or apply settings.", obj(json!({"section":{"type":"string"},"generation":{"type":"string"},"changes":{"type":"object"}}), json!(["section","generation","changes"])), obj(json!({"before":{"type":"object"},"after":{"type":"object"},"writes":{"type":"boolean"},"applies":{"type":"boolean"}}), json!(["before","after","writes","applies"]))),
        read_tool(
            "config.get",
            "Read configuration",
            "Shows one section of Symbiot's settings.",
            "Returns effective values, origins, and a generation identifier.",
            obj(json!({"section": {"type": "string", "maxLength": 64}}), json!(["section"])),
            obj(
                json!({"section": {"type": "string"}, "values": {"type": "object"}, "origins":{"type":"object"}, "generation":{"type":"string"}}),
                json!(["section", "values", "origins", "generation"]),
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
             /proc cannot produce an instantaneous sample. Multithreaded \
             processes can exceed 100% because thread CPU is summed. No alerts: \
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
    ];
    shipped.extend(desktop_tools());
    shipped
}

/// The shipped set first, then any descriptors installed on disk. Starting
/// from `shipped()` is the difference between an Agent that serves its tools
/// and one that serves an empty `tools.list` because nothing was installed.
pub fn load() -> Vec<Value> {
    load_from("/usr/share/symbiot/tools")
}

pub fn load_from(installed: &str) -> Vec<Value> {
    let mut out = shipped();
    let shipped = out.len();
    for dir in [installed, "tools/fixtures/tools"] {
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

fn desktop_tools() -> Vec<Value> {
    let mut out = Vec::new();
    for (name, title) in [
        ("system.capabilities", "Capture and service capabilities"),
        ("geo.status", "Local location database status"),
        ("traffic.status", "Proxy status"),
        ("traffic.requests", "Captured proxy requests"),
        ("privacy.list", "HTTP privacy policies"),
        ("ml.dataset_health", "Local training status"),
        ("ml.labels", "Human event labels"),
        ("ml.export_dataset", "Export labeled features"),
        ("ml.score_event", "Score recent events"),
        ("terminal.history", "Watched command history"),
        ("checkpoints.list", "Configuration checkpoints"),
        ("canvas.get", "Saved event routing"),
    ] {
        let input = if name == "ml.export_dataset" {
            obj(
                json!({"offset":{"type":"integer","minimum":0,"maximum":10000},"limit":{"type":"integer","minimum":1,"maximum":200}}),
                json!([]),
            )
        } else {
            obj(json!({}), json!([]))
        };
        let mut d = read_tool(
            name,
            title,
            title,
            "Live local service backed by the encrypted Agent store.",
            input,
            json!({"type":"object"}),
        );
        if name == "ml.export_dataset" {
            d["actors"] = json!(["human", "remote_human"]);
        }
        out.push(d);
    }
    out.push(read_tool("network.group_destinations","An app's destinations","Observed destinations for an explicit set of stable process identities.","No pid-only or name-only attribution. Counts cover the retained session window.",obj(json!({"processes":{"type":"array","maxItems":5000,"items":{"type":"object","properties":{"pid":{"type":"integer","minimum":1,"maximum":4294967295_u64},"start_ms":{"type":"integer","minimum":0,"maximum":9007199254740991_u64}},"required":["pid","start_ms"],"additionalProperties":false}}}),json!(["processes"])),json!({"type":"object"})));
    out.push(read_tool(
        "geo.lookup",
        "Look up an IP locally",
        "Approximate coordinates from the installed local database.",
        "No external requests are made.",
        obj(
            json!({"ip":{"type":"string","minLength":1,"maxLength":64}}),
            json!(["ip"]),
        ),
        json!({"type":"object"}),
    ));
    let string = |n| json!({"type":"string","minLength":1,"maxLength":n});
    let boolean = json!({"type":"boolean"});
    let writes = vec![
        (
            "geo.set_home",
            "Set this computer's approximate map location",
            "config_change",
            "write",
            "",
            json!({"latitude":{"type":"number","minimum":-90,"maximum":90},"longitude":{"type":"number","minimum":-180,"maximum":180},"label":string(120),"source":{"type":"string","enum":["manual","public_ip"]}}),
            json!(["latitude", "longitude", "label"]),
        ),
        (
            "geo.clear_home",
            "Clear this computer's map location",
            "config_change",
            "write",
            "",
            json!({}),
            json!([]),
        ),
        (
            "geo.configure",
            "Choose the local GeoIP database directory",
            "config_change",
            "write",
            "",
            json!({"directory":string(4096)}),
            json!(["directory"]),
        ),
        (
            "ml.cancel_training",
            "Cancel local training",
            "model_change",
            "write",
            "",
            json!({}),
            json!([]),
        ),
        (
            "profiles.set_active",
            "Change the execution profile for this session",
            "config_change",
            "destructive",
            "",
            json!({"name":{"type":"string","enum":["read-only","routine-maintenance","full-control"]}}),
            json!(["name"]),
        ),
        (
            "traffic.start",
            "Start the explicit loopback proxy",
            "config_change",
            "write",
            "",
            json!({}),
            json!([]),
        ),
        (
            "traffic.stop",
            "Stop accepting proxy connections",
            "config_change",
            "write",
            "",
            json!({}),
            json!([]),
        ),
        (
            "privacy.set_enabled",
            "Change an HTTP privacy policy",
            "policy_change",
            "write",
            "privacy.set_enabled",
            json!({"id":string(80),"enabled":boolean}),
            json!(["id", "enabled"]),
        ),
        (
            "rules.set_enabled",
            "Change a detection rule",
            "policy_change",
            "write",
            "rules.set_enabled",
            json!({"id":string(128),"enabled":boolean}),
            json!(["id", "enabled"]),
        ),
        (
            "ml.set_label",
            "Label a captured event",
            "model_change",
            "write",
            "",
            json!({"event_id":string(128),"event_ids":{"type":"array","minItems":1,"maxItems":500,"items":{"type":"string","maxLength":128}},"label":{"type":"string","enum":["normal","suspicious","anomaly","exclude"]}}),
            json!(["label"]),
        ),
        (
            "ml.train",
            "Train a local isolation forest",
            "model_change",
            "write",
            "",
            json!({"seed":{"type":"integer","minimum":1,"maximum":4294967295u64}}),
            json!([]),
        ),
        (
            "ml.activate_model",
            "Activate a trained model",
            "model_change",
            "write",
            "",
            json!({"id":string(128)}),
            json!(["id"]),
        ),
        (
            "file.baseline.reconcile",
            "Reconcile file baseline",
            "config_change",
            "write",
            "",
            json!({"roots":{"type":"array","minItems":1,"maxItems":8,"items":{"type":"string","maxLength":4096}},"gap_detected":{"type":"boolean"}}),
            json!(["roots", "gap_detected"]),
        ),
        (
            "docker.reconcile",
            "Reconcile Docker inventory",
            "config_change",
            "write",
            "",
            json!({"gap_detected":{"type":"boolean"}}),
            json!(["gap_detected"]),
        ),
        (
            "file.baseline.stop_watching",
            "Stop file watching and delete its baseline",
            "config_change",
            "write",
            "",
            json!({}),
            json!([]),
        ),
        (
            "docker.stop_watching",
            "Stop Docker event watching and delete its baseline",
            "config_change",
            "write",
            "",
            json!({}),
            json!([]),
        ),
        (
            "assessment.jobs.start",
            "Review local inventory",
            "config_change",
            "write",
            "",
            json!({"kind":{"type":"string","enum":["process_inventory","package_inventory"]}}),
            json!([]),
        ),
        (
            "config_check.runs.start",
            "Save configuration preview",
            "config_change",
            "write",
            "",
            json!({}),
            json!([]),
        ),
        (
            "vulnerability.evaluations.start",
            "Review known package vulnerabilities",
            "config_change",
            "write",
            "",
            json!({}),
            json!([]),
        ),
        (
            "lookups.update",
            "Update a named lookup list",
            "config_change",
            "write",
            "",
            json!({"name":string(80),"kind":{"type":"string","enum":["ip","cidr","domain","hash","string"]},"values":{"type":"array","maxItems":2048,"items":{"type":"string","maxLength":256}},"append":{"type":"boolean"}}),
            json!(["name", "kind", "values"]),
        ),
        (
            "content.import",
            "Import offline content",
            "config_change",
            "write",
            "",
            json!({"trust":{"type":"string","enum":["unverified","verified"]},"content":{"type":"object"}}),
            json!(["trust", "content"]),
        ),
        (
            "terminal.run",
            "Run a watched command as the Agent user",
            "shell_exec",
            "destructive",
            "",
            json!({"command":string(8192),"native_session":string(128)}),
            json!(["command"]),
        ),
        (
            "checkpoints.create",
            "Save a configuration or workspace file checkpoint",
            "config_change",
            "write",
            "",
            json!({"path":string(4096),"title":string(200)}),
            json!([]),
        ),
        (
            "checkpoints.restore",
            "Restore a checkpoint and preserve the previous contents",
            "file_write",
            "destructive",
            "",
            json!({"id":string(128),"expected_hash":string(128)}),
            json!(["id"]),
        ),
        (
            "canvas.save",
            "Save event review routing",
            "config_change",
            "write",
            "",
            json!({"graph":{"type":"object"}}),
            json!(["graph"]),
        ),
    ];
    for (name, title, category, effect, undo, props, required) in writes {
        let mut d=write_tool(name,title,title,"Runs through plan and human confirmation. See the result for persistence and execution state.",category,effect,undo,obj(props,required));
        if name == "lookups.update" {
            d["technical"] = json!("A human validates and atomically saves a bounded named list in the encrypted Agent store. Replay and live detection use the resulting generation; the audit records metadata only.");
            d["actors"] = json!(["human"]);
            d["idempotent"] = json!(false);
            d["output_schema"] = obj(json!({"revision":{"type":"integer"},"digest":{"type":"string"},"name":{"type":"string"},"count":{"type":"integer"}}), json!(["revision","digest","name","count"]));
        }
        if name == "content.import" {
            d["technical"]=json!("Validates bounded offline content and atomically activates it as explicitly unverified; signing keys are not configured.");
            d["remote"] = json!(false);
            d["actors"] = json!(["human"]);
            d["idempotent"] = json!(false);
            d["output_schema"] = obj(
                json!({"generation":{"type":"string"},"trust":{"type":"string"}}),
                json!(["generation", "trust"]),
            );
        }
        if name == "file.baseline.stop_watching" || name == "docker.stop_watching" {
            d["technical"]=json!("Stops the local event watcher and deletes its encrypted inventory baseline. This affects only this Agent and is audited.");
            d["remote"] = json!(false);
            d["actors"] = json!(["human"]);
            d["idempotent"] = json!(false);
            d["output_schema"] = obj(json!({"stopped":{"type":"boolean"}}), json!(["stopped"]));
        }
        if name == "docker.reconcile" {
            d["technical"]=json!("Queries only the local Docker Unix socket with a 3 second timeout, a 2 MiB response cap, and a 1,000-container cap. It stores whitelisted container metadata only and never controls containers.");
            d["remote"] = json!(false);
            d["actors"] = json!(["human"]);
            d["idempotent"] = json!(false);
            d["output_schema"] = obj(
                json!({"available":{"type":"boolean"},"status":{"type":"string"},"uncertain":{"type":"boolean"},"counts":{"type":"object"}}),
                json!(["available", "status", "uncertain", "counts"]),
            );
        }
        if name == "file.baseline.reconcile" {
            d["technical"]=json!("A local human scans up to eight explicitly selected folders, at most 2,000 files, depth 12, and 500 ms. Paths are not returned; incomplete scans retain the prior generation and mark it uncertain.");
            d["remote"] = json!(false);
            d["actors"] = json!(["human"]);
            d["idempotent"] = json!(false);
            d["output_schema"] = obj(
                json!({"generation":{"type":"string"},"status":{"type":"string"},"uncertain":{"type":"boolean"},"counts":{"type":"object"}}),
                json!(["status", "uncertain", "counts"]),
            );
        }
        if name == "config_check.runs.start" {
            d["technical"] = json!("A local human saves a fresh bounded 50-check preview in encrypted Agent history. It remains partial and non-passing; a lost reply requires inspection before another run.");
            d["remote"] = json!(false);
            d["actors"] = json!(["human"]);
            d["idempotent"] = json!(false);
            d["output_schema"] = obj(json!({"run":{"type":"object"}}), json!(["run"]));
        }
        if name == "assessment.jobs.start" {
            d["technical"]=json!("A local human explicitly starts this bounded inventory job; admission is durable and audited.");
            d["remote"] = json!(false);
            d["actors"] = json!(["human"]);
            d["idempotent"] = json!(false);
            d["output_schema"] = obj(json!({"job":{"type":"object"}}), json!(["job"]));
        }
        if name == "terminal.run" {
            d["technical"]=json!("Local human Command mode runs immediately and is audited. AI tool calls require a plan and approval.");
            d["idempotent"] = json!(false);
            d["remote"] = json!(false);
        }
        out.push(d);
    }
    out
}

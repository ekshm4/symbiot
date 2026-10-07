//! Normalization, increment 1 — behaviours 4 and 5.
//!
//! Test names are the contract from
//! `03-agent/03-event-pipeline/normalization/tech.md`: `safety_net_redaction`
//! and `size_cap`. Behaviours 1, 2, 3, 6 and 7 are increment 0's and live in
//! `config_and_normalize.rs` and `pipeline_order.rs`.

use serde_json::{json, Value};
use symbiotd::normalize::{Normalizer, MAX_EVENT_BYTES};
use symbiotd::redact::MASK;

/// A producer-shaped event: all six of `normalize::REQUIRED` present.
///
/// `@timestamp` is the one that is easy to forget, and forgetting it makes
/// every event in a test file get rejected by behaviour 1 before it reaches
/// the code under test — which looks exactly like the code under test being
/// broken.
fn producer_event(module: &str) -> Value {
    json!({
        "@timestamp": "2026-10-07T09:00:00Z",
        "event": {"kind": "event", "category": "process", "type": "start",
                  "action": "exec", "outcome": "success", "module": module},
        "process": {"pid": 4242, "name": "deploy.sh",
                    "executable": "/usr/local/bin/deploy.sh"},
    })
}

fn size_of(e: &Value) -> usize {
    serde_json::to_vec(e).expect("serializable").len()
}

// --------------------------------------------------------------- behaviour 4

#[test]
fn safety_net_redaction() {
    let n = Normalizer::new("agent-1", "0.1.0", "host-1", 0);

    // A producer that did NOT redact. `redact.rs` knows AKIA as an AWS access
    // key id, so this is a secret the net must catch.
    let mut leaky = producer_event("capture.process");
    leaky["process"]["command_line"] =
        json!("aws s3 sync --key AKIAIOSFODNN7EXAMPLE /srv/data");
    let out = n.normalize(leaky, "2026-10-07T09:00:01Z").expect("accepted");

    let cmd = out["process"]["command_line"].as_str().expect("a string");
    assert!(!cmd.contains("AKIAIOSFODNN7EXAMPLE"),
            "the secret survived the safety net: {cmd}");
    assert!(cmd.contains(MASK), "the value must be masked, not deleted: {cmd}");
    assert!(cmd.contains("aws s3 sync"),
            "only the secret is removed, not the whole field: {cmd}");

    // The redaction is RECORDED, with the field that held it and the reason,
    // and marked as a late one so a reader can tell the net's work from the
    // producer's.
    let ledger = out["symbiot"]["redactions"].as_array().expect("a ledger");
    assert_eq!(ledger.len(), 1, "exactly one new redaction: {ledger:?}");
    assert_eq!(ledger[0]["field"], "process.command_line");
    assert_eq!(ledger[0]["reason"], "aws_access_key_id");
    assert_eq!(ledger[0]["stage"], "late_redaction");

    // And COUNTED, against the producing module — the module is the thing that
    // has to be fixed.
    let (total, by_module) = n.late_redactions();
    assert_eq!(total, 1);
    assert_eq!(by_module.get("capture.process").copied(), Some(1));

    // A second leaky event from a DIFFERENT module is attributed to that one,
    // so the counter cannot be a single global number wearing a map's clothes.
    let mut other = producer_event("modules.updater");
    other["process"]["command_line"] = json!("curl -H 'token: ghp_0123456789abcdef'");
    let out2 = n.normalize(other, "2026-10-07T09:00:02Z").expect("accepted");
    assert_eq!(out2["symbiot"]["redactions"][0]["reason"], "github_token");
    let (total, by_module) = n.late_redactions();
    assert_eq!(total, 2);
    assert_eq!(by_module.get("capture.process").copied(), Some(1));
    assert_eq!(by_module.get("modules.updater").copied(), Some(1));
}

#[test]
fn safety_net_redaction_counts_nothing_when_the_producer_did_its_job() {
    // The negative half of behaviour 4, and the half that makes the positive
    // half mean something. A counter that only ever goes up proves nothing;
    // this asserts it stays at zero for an event with no secret in it, and
    // for one whose secret the producer had already masked.
    let n = Normalizer::new("agent-1", "0.1.0", "host-1", 0);

    let clean = producer_event("capture.process");
    let out = n.normalize(clean, "2026-10-07T09:00:00Z").expect("accepted");
    assert_eq!(out["symbiot"]["redactions"].as_array().expect("ledger").len(), 0);
    assert_eq!(n.late_redactions().0, 0, "a clean event is not a late redaction");

    // Already redacted upstream: the value carries the mask and the producer's
    // own ledger entry. Re-scanning must not count the same removal twice,
    // and must not touch the recorded reason.
    let mut already = producer_event("capture.process");
    already["process"]["command_line"] = json!(format!("aws s3 sync --key {MASK}"));
    already["symbiot"] = json!({"redactions": [
        {"field": "process.command_line", "reason": "aws_access_key_id"}
    ]});
    let out = n.normalize(already, "2026-10-07T09:00:00Z").expect("accepted");
    let ledger = out["symbiot"]["redactions"].as_array().expect("ledger");
    assert_eq!(ledger.len(), 1, "no second entry for an already-masked value");
    assert_eq!(ledger[0]["reason"], "aws_access_key_id");
    assert!(ledger[0].get("stage").is_none(),
            "the producer's own entry must not be relabelled as the net's");
    assert_eq!(n.late_redactions().0, 0);
}

#[test]
fn safety_net_redaction_runs_before_the_size_cap() {
    // Order matters in one direction only. Truncating first can cut a secret
    // in half, after which the scanner finds nothing and the first half is
    // stored as clean data.
    let n = Normalizer::new("agent-1", "0.1.0", "host-1", 0);
    let mut big = producer_event("capture.process");
    // The secret sits at the very end of a field far over the cap, so a
    // truncate-then-redact order would drop its tail and leave a prefix.
    let filler = "x".repeat(MAX_EVENT_BYTES + 4096);
    big["process"]["command_line"] =
        json!(format!("{filler} --key AKIAIOSFODNN7EXAMPLE"));

    let out = n.normalize(big, "2026-10-07T09:00:00Z").expect("accepted");
    assert_eq!(n.late_redactions().0, 1, "the net saw the secret before the cut");
    let body = serde_json::to_string(&out).expect("serializable");
    assert!(!body.contains("AKIAIOSFODNN7EXAMPLE"));
    // Not even a fragment long enough to be the key id.
    assert!(!body.contains("AKIAIOSFODNN7"),
            "a prefix of the key survived, which is the bug this order prevents");
}

// --------------------------------------------------------------- behaviour 5

#[test]
fn size_cap() {
    let n = Normalizer::new("agent-1", "0.1.0", "host-1", 0);

    let mut big = producer_event("capture.process");
    // Two oversized text fields of different lengths, so "longest first" has
    // something to order. Together they are ~96 KB, well over the 64 KB cap.
    let long = "L".repeat(64 * 1024);
    let short = "S".repeat(32 * 1024);
    big["process"]["command_line"] = json!(long);
    big["process"]["working_directory"] = json!(short);

    let out = n.normalize(big, "2026-10-07T09:00:00Z").expect("accepted");

    // The cap holds, WITH the tag counted. The tag is added before the shrink
    // loop measures; adding it afterwards left the event 3 bytes over, which
    // is exactly the kind of failure a `<` assertion with slack would hide.
    assert!(size_of(&out) <= MAX_EVENT_BYTES,
            "{} bytes is over the {MAX_EVENT_BYTES} byte cap", size_of(&out));
    let tags = out["symbiot"]["tags"].as_array().expect("tags");
    assert!(tags.iter().any(|t| t == "truncated"), "the event must say so: {tags:?}");

    // Longest first: the 64 KB field is cut, and the 32 KB one is left whole
    // because cutting the longest already brought the event under the cap.
    let cmd = out["process"]["command_line"].as_str().expect("a string");
    assert!(cmd.len() < long.len(), "the longest field was not truncated");
    assert!(cmd.ends_with("…[truncated]"), "a cut field must say it was cut: {cmd:?}");
    assert_eq!(out["process"]["working_directory"].as_str().expect("a string").len(),
               short.len(),
               "the shorter field was cut although cutting the longest sufficed");

    // The envelope survives. An event that fits but has lost its category is
    // worse than one that is large: nothing can query it and nothing can
    // place it in order.
    assert_eq!(out["event"]["category"], "process");
    assert_eq!(out["event"]["type"], "start");
    assert_eq!(out["event"]["module"], "capture.process");
    assert_eq!(out["@timestamp"], "2026-10-07T09:00:00Z");
    assert_eq!(out["agent"]["id"], "agent-1");
    assert_eq!(out["host"]["hostname"], "host-1");
    assert!(out["event"]["id"].as_str().expect("an id").len() == 26);
    assert_eq!(out["event"]["sequence"], 1);
}

#[test]
fn size_cap_leaves_an_event_under_the_limit_exactly_as_it_was() {
    // The miss case. Without it, a truncator that truncated everything would
    // pass the test above.
    let n = Normalizer::new("agent-1", "0.1.0", "host-1", 0);
    let mut ok = producer_event("capture.process");
    let cmd = "deploy.sh --stage prod";
    ok["process"]["command_line"] = json!(cmd);

    let out = n.normalize(ok, "2026-10-07T09:00:00Z").expect("accepted");
    assert_eq!(out["process"]["command_line"], cmd, "untouched");
    assert!(out["symbiot"].get("tags").is_none(),
            "an event that fits must not be tagged truncated: {:?}", out["symbiot"]);
    assert!(size_of(&out) < MAX_EVENT_BYTES);
}

#[test]
fn size_cap_holds_for_an_event_only_just_over_the_limit() {
    // The case that produced the off-by-3-bytes bug: an event whose single
    // long field is barely over the cap, where the ~20 bytes of the
    // `truncated` tag decide whether the result fits.
    let n = Normalizer::new("agent-1", "0.1.0", "host-1", 0);
    let base = size_of(&producer_event("capture.process"));
    for extra in [1usize, 8, 64, 512] {
        let mut e = producer_event("capture.process");
        // Envelope fields the normalizer adds (id, sequence, agent, host,
        // schema, symbiot) are a few hundred bytes, so overshoot generously
        // and let the loop find the edge by measurement rather than by
        // prediction.
        let fill = MAX_EVENT_BYTES - base + extra + 600;
        e["process"]["command_line"] = json!("f".repeat(fill));
        let out = n.normalize(e, "2026-10-07T09:00:00Z").expect("accepted");
        assert!(size_of(&out) <= MAX_EVENT_BYTES,
                "extra={extra}: {} bytes, over the cap by {}",
                size_of(&out), size_of(&out) - MAX_EVENT_BYTES);
        assert!(out["symbiot"]["tags"].as_array().expect("tags")
                    .iter().any(|t| t == "truncated"));
    }
}

//! Validated offline content imports with explicit unverified or configured Ed25519 trust.
use crate::store::ModuleStore;
use ed25519_dalek::{Signature, VerifyingKey};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

pub const MAX_CONTENT_BYTES: usize = 2 * 1024 * 1024;
pub const MAX_ENTRIES: usize = 25_000;
#[cfg(test)]
const NS: &str = "content.generations";

fn valid_version(s: &str) -> bool {
    let parts: Vec<_> = s.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.parse::<u32>().is_ok())
}
fn valid_domain(s: &str) -> bool {
    s.len() <= 253
        && !s.is_empty()
        && s.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && label.as_bytes()[0].is_ascii_alphanumeric()
                && label.as_bytes()[label.len() - 1].is_ascii_alphanumeric()
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
}
fn valid_timestamp(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 20
        || b[4] != b'-'
        || b[7] != b'-'
        || b[10] != b'T'
        || b[13] != b':'
        || b[16] != b':'
        || b[19] != b'Z'
        || !b
            .iter()
            .enumerate()
            .all(|(i, c)| [4, 7, 10, 13, 16, 19].contains(&i) || c.is_ascii_digit())
    {
        return false;
    }
    let number = |start: usize, end: usize| s[start..end].parse::<u32>().unwrap_or(0);
    let year = number(0, 4);
    let month = number(5, 7);
    let day = number(8, 10);
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    year > 0
        && day > 0
        && day <= days
        && number(11, 13) < 24
        && number(14, 16) < 60
        && number(17, 19) < 60
}
fn allowed_keys(row: &Value, allowed: &[&str]) -> bool {
    row.as_object()
        .is_some_and(|o| o.keys().all(|k| allowed.contains(&k.as_str())))
}
fn validate_entries(kind: &str, entries: &[Value]) -> Result<(), String> {
    if entries.len() > MAX_ENTRIES {
        return Err(format!("Content exceeds the {MAX_ENTRIES}-entry limit"));
    }
    for (i, row) in entries.iter().enumerate() {
        let fail = |reason: &str| format!("Entry {}: {reason}", i + 1);
        if kind == "ioc_feed" {
            if !allowed_keys(row, &["type", "value"]) {
                return Err(fail("only type and value fields are allowed"));
            }
            let ty = row["type"].as_str().unwrap_or("");
            let value = row["value"].as_str().unwrap_or("");
            if value.len() > 512 {
                return Err(fail("indicator is too long"));
            }
            let valid = match ty {
                "ip" => value.parse::<std::net::IpAddr>().is_ok(),
                "domain" => valid_domain(value),
                "sha256" => value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit()),
                _ => false,
            };
            if !valid {
                return Err(fail("expected a valid ip, domain, or sha256 indicator"));
            }
        } else {
            if !allowed_keys(
                row,
                &[
                    "package",
                    "ecosystem",
                    "version_range",
                    "advisory",
                    "severity",
                    "summary",
                ],
            ) {
                return Err(fail("unknown vulnerability record field"));
            }
            let ecosystem = row["ecosystem"].as_str().unwrap_or("");
            let severity = row["severity"].as_str().unwrap_or("");
            if row["package"]
                .as_str()
                .is_none_or(|s| s.is_empty() || s.len() > 256)
            {
                return Err(fail("package is required and capped at 256 bytes"));
            }
            if !matches!(ecosystem, "npm" | "pypi" | "cargo" | "apt" | "generic") {
                return Err(fail("unsupported package ecosystem"));
            }
            if row["version_range"]
                .as_str()
                .is_none_or(|s| s.is_empty() || s.len() > 512)
            {
                return Err(fail("version_range is required and capped at 512 bytes"));
            }
            if row["advisory"]
                .as_str()
                .is_none_or(|s| s.is_empty() || s.len() > 128)
            {
                return Err(fail("advisory is required and capped at 128 bytes"));
            }
            if !matches!(severity, "critical" | "high" | "medium" | "low" | "unknown") {
                return Err(fail("invalid severity"));
            }
        }
    }
    Ok(())
}

const CONTENT_KINDS: [&str; 2] = ["ioc_feed", "vulnerability_feed"];
const SIGNING_DOMAIN: &[u8] = b"symbiot-content-v1\0";

fn decode_hex<const N: usize>(value: &str) -> Result<[u8; N], String> {
    if value.len() != N * 2 {
        return Err(format!("Expected {} hexadecimal characters", N * 2));
    }
    let mut bytes = [0u8; N];
    for (index, pair) in value.as_bytes().chunks_exact(2).enumerate() {
        let digit = |byte: u8| match byte {
            b'0'..=b'9' => Some(byte - b'0'),
            b'a'..=b'f' => Some(byte - b'a' + 10),
            b'A'..=b'F' => Some(byte - b'A' + 10),
            _ => None,
        };
        bytes[index] = (digit(pair[0]).ok_or("Expected hexadecimal characters")? << 4)
            | digit(pair[1]).ok_or("Expected hexadecimal characters")?;
    }
    Ok(bytes)
}

pub fn valid_public_key_hex(value: &str) -> bool {
    decode_hex::<32>(value)
        .ok()
        .and_then(|bytes| VerifyingKey::from_bytes(&bytes).ok())
        .is_some()
}

fn validate_signature_envelope(envelope: &Value) -> Result<(), String> {
    if !allowed_keys(envelope, &["algorithm", "key_id", "value"])
        || envelope["algorithm"] != "ed25519"
    {
        return Err("Signature must use an Ed25519 signature object".into());
    }
    let key_id = envelope["key_id"]
        .as_str()
        .ok_or("Signature key_id is required")?;
    if key_id.is_empty()
        || key_id.len() > 64
        || !key_id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err("Signature key_id is invalid".into());
    }
    let value = envelope["value"]
        .as_str()
        .ok_or("Signature value is required")?;
    decode_hex::<64>(value)?;
    Ok(())
}

fn verify_content(
    content: &Value,
    trusted_keys: &BTreeMap<String, String>,
) -> Result<String, String> {
    let envelope = &content["signature"];
    if !allowed_keys(envelope, &["algorithm", "key_id", "value"])
        || envelope["algorithm"] != "ed25519"
    {
        return Err("A verified bundle requires an Ed25519 signature object".into());
    }
    let key_id = envelope["key_id"]
        .as_str()
        .ok_or("Signature key_id is required")?;
    let public_hex = trusted_keys
        .get(key_id)
        .ok_or("Signature key is not configured on this Agent")?;
    let public_bytes = decode_hex::<32>(public_hex)?;
    let public_key =
        VerifyingKey::from_bytes(&public_bytes).map_err(|_| "Configured signing key is invalid")?;
    let signature_hex = envelope["value"]
        .as_str()
        .ok_or("Signature value is required")?;
    let signature_bytes = decode_hex::<64>(signature_hex)?;
    let signature =
        Signature::from_slice(&signature_bytes).map_err(|_| "Signature bytes are invalid")?;
    let mut unsigned = content.clone();
    unsigned
        .as_object_mut()
        .ok_or("Content bundle must be an object")?
        .remove("signature");
    let mut message = SIGNING_DOMAIN.to_vec();
    message.extend(serde_json::to_vec(&unsigned).map_err(|e| e.to_string())?);
    public_key
        .verify_strict(&message, &signature)
        .map_err(|_| "Content signature does not match the configured key")?;
    Ok(key_id.to_owned())
}

fn active_manifest<'a>(saved: &'a Value, kind: &str) -> Option<&'a Value> {
    if saved["schema_version"] == 2 {
        saved["active_by_kind"]
            .get(kind)
            .filter(|v| v["kind"] == kind)
    } else if saved["kind"] == kind {
        Some(saved)
    } else {
        None
    }
}

/// Internal evaluator access to the active validated manifest. This never
/// exposes the content body through the public status tool.
pub fn active_kind(store: &ModuleStore<'_>, kind: &str) -> Result<Option<Value>, String> {
    let Some(saved) = store.get("active").map_err(|e| e.to_string())? else {
        return Ok(None);
    };
    Ok(active_manifest(&saved, kind).cloned())
}

fn manifest_status(manifest: &Value) -> Value {
    json!({"available":true,"generation":manifest["generation"],"kind":manifest["kind"],
        "version":manifest["version"],"trust":manifest["trust"],"entry_count":manifest["entry_count"],
        "generated_at":manifest["generated_at"],"imported_at":manifest["imported_at"],
        "signing_key_id":manifest["signing_key_id"]})
}

/// Validate the complete candidate before performing one atomic active-row write.
pub fn import(
    store: &ModuleStore<'_>,
    now: &str,
    trust: &str,
    content: &Value,
) -> Result<Value, String> {
    import_with_keys(store, now, trust, content, &BTreeMap::new())
}

pub fn import_with_keys(
    store: &ModuleStore<'_>,
    now: &str,
    trust: &str,
    content: &Value,
    trusted_keys: &BTreeMap<String, String>,
) -> Result<Value, String> {
    if !matches!(trust, "unverified" | "verified") {
        return Err("Trust must be explicitly marked verified or unverified".into());
    }
    let bytes = serde_json::to_vec(content).map_err(|e| e.to_string())?;
    if bytes.len() > MAX_CONTENT_BYTES {
        return Err(format!(
            "Content exceeds the {} byte limit",
            MAX_CONTENT_BYTES
        ));
    }
    if !allowed_keys(
        content,
        &[
            "schema_version",
            "kind",
            "version",
            "generated_at",
            "entries",
            "signature",
        ],
    ) {
        return Err("Content bundle has unknown fields".into());
    }
    if content["schema_version"].as_u64() != Some(1) {
        return Err("schema_version must be 1".into());
    }
    let kind = content["kind"].as_str().unwrap_or("");
    if !matches!(kind, "ioc_feed" | "vulnerability_feed") {
        return Err("kind must be ioc_feed or vulnerability_feed".into());
    }
    let version = content["version"].as_str().unwrap_or("");
    if !valid_version(version) {
        return Err("version must use three numeric components, such as 1.2.3".into());
    }
    if content["generated_at"]
        .as_str()
        .is_none_or(|s| !valid_timestamp(s))
    {
        return Err("generated_at must be an RFC3339 UTC timestamp ending in Z".into());
    }
    let entries = content["entries"]
        .as_array()
        .ok_or("entries must be an array")?;
    validate_entries(kind, entries)?;
    if let Some(envelope) = content.get("signature") {
        validate_signature_envelope(envelope)?;
    }
    let signing_key_id = if trust == "verified" {
        Some(verify_content(content, trusted_keys)?)
    } else {
        None
    };
    let hash = format!("{:x}", Sha256::digest(&bytes));
    let generation = format!("sha256:{hash}");
    let manifest = json!({
        "generation":generation, "kind":kind, "version":version,
        "schema_version":1, "generated_at":content["generated_at"],
        "imported_at":now, "trust":trust, "signing_key_id":signing_key_id,
        "entry_count":entries.len(), "content_bytes":bytes.len(),
        "data":content
    });
    let mut active_by_kind = json!({});
    if let Some(saved) = store.get("active").map_err(|e| e.to_string())? {
        if saved["schema_version"] == 2 {
            let existing = saved["active_by_kind"]
                .as_object()
                .ok_or("Saved active content index is invalid")?;
            for (existing_kind, existing_manifest) in existing {
                if !CONTENT_KINDS.contains(&existing_kind.as_str())
                    || existing_manifest["kind"] != existing_kind.as_str()
                {
                    return Err("Saved active content index is invalid".into());
                }
                active_by_kind[existing_kind] = existing_manifest.clone();
            }
        } else {
            let previous_kind = saved["kind"].as_str().unwrap_or("").to_owned();
            if !CONTENT_KINDS.contains(&previous_kind.as_str()) {
                return Err("Saved active content generation is invalid".into());
            }
            active_by_kind[previous_kind.as_str()] = saved;
        }
    }
    active_by_kind[kind] = manifest;
    let active = json!({"schema_version":2,"latest_kind":kind,"active_by_kind":active_by_kind});
    store.put("active", &active).map_err(|e| e.to_string())?;
    Ok(json!({
        "generation":generation, "kind":kind, "version":version,
        "trust":trust, "signing_key_id":signing_key_id, "entry_count":entries.len(),
        "content_bytes":bytes.len(), "imported_at":now
    }))
}

/// Compare retained replay events with an explicitly imported IOC generation.
/// This is a read-only preview; unverified matches never become alerts or verdicts.
pub fn preview_ioc_matches(store: &ModuleStore<'_>, events: &[Value]) -> Result<Value, String> {
    const MAX_MATCHES: usize = 100;
    const MAX_EVENTS: usize = 100;
    const MAX_EVENT_BYTES: usize = 32 * 1024;
    let Some(saved) = store.get("active").map_err(|e| e.to_string())? else {
        return Ok(
            json!({"available":false,"reason":"No offline content generation is active.","match_count":0,"matched_event_count":0,"truncated":false,"matches":[]}),
        );
    };
    let Some(active) = active_manifest(&saved, "ioc_feed") else {
        return Ok(
            json!({"available":false,"reason":"No IOC feed is active.","trust":"none","match_count":0,"matched_event_count":0,"truncated":false,"matches":[]}),
        );
    };
    let mut indicators = std::collections::HashSet::<(String, String)>::new();
    if let Some(rows) = active["data"]["entries"].as_array() {
        for row in rows {
            let kind = row["type"].as_str().unwrap_or("");
            let value = row["value"].as_str().unwrap_or("");
            let normalized = match kind {
                "domain" => value.trim_end_matches('.').to_ascii_lowercase(),
                "sha256" => value.to_ascii_lowercase(),
                "ip" => value
                    .parse::<std::net::IpAddr>()
                    .map(|ip| ip.to_string())
                    .unwrap_or_default(),
                _ => String::new(),
            };
            if !normalized.is_empty() {
                indicators.insert((kind.to_owned(), normalized));
            }
        }
    }
    let mut match_count = 0usize;
    let mut matched_events = std::collections::HashSet::new();
    let mut matches = Vec::new();
    let mut truncated = false;
    let mut oversized_event_count = 0usize;
    let mut processed_event_count = 0usize;
    for event in events.iter().take(MAX_EVENTS) {
        if serde_json::to_vec(event).map_or(true, |bytes| bytes.len() > MAX_EVENT_BYTES) {
            oversized_event_count += 1;
            continue;
        }
        processed_event_count += 1;
        let mut observed = std::collections::HashSet::<(String, String)>::new();
        for pointer in [
            "/source/ip",
            "/destination/ip",
            "/process/hash/sha256",
            "/file/hash/sha256",
            "/dns/question/name",
            "/url/domain",
        ] {
            if let Some(value) = event.pointer(pointer).and_then(Value::as_str) {
                let kind = if pointer.ends_with("/ip") {
                    "ip"
                } else if pointer.ends_with("/sha256") {
                    "sha256"
                } else {
                    "domain"
                };
                let normalized = match kind {
                    "domain" => value.trim_end_matches('.').to_ascii_lowercase(),
                    "sha256" => value.to_ascii_lowercase(),
                    _ => value
                        .parse::<std::net::IpAddr>()
                        .map(|ip| ip.to_string())
                        .unwrap_or_default(),
                };
                if !normalized.is_empty() {
                    observed.insert((kind.to_owned(), normalized));
                }
            }
        }
        if let Some(related) = event.pointer("/related/ip").and_then(Value::as_array) {
            for value in related.iter().filter_map(Value::as_str) {
                if let Ok(ip) = value.parse::<std::net::IpAddr>() {
                    observed.insert(("ip".into(), ip.to_string()));
                }
            }
        }
        let event_id = event
            .pointer("/event/id")
            .and_then(Value::as_str)
            .unwrap_or("unknown");
        let mut observed = observed.into_iter().collect::<Vec<_>>();
        observed.sort();
        for (kind, value) in observed {
            if indicators.contains(&(kind.clone(), value)) {
                match_count = match_count.saturating_add(1);
                matched_events.insert(event_id.to_owned());
                if matches.len() < MAX_MATCHES {
                    matches.push(json!({"event_id":event_id,"indicator_type":kind}));
                } else {
                    truncated = true;
                }
            }
        }
    }
    let input_truncated = events.len() > MAX_EVENTS || oversized_event_count > 0;
    Ok(
        json!({"available":true,"generation":active["generation"],"trust":active["trust"],"match_count":match_count,
        "event_count":processed_event_count,"oversized_event_count":oversized_event_count,
        "matched_event_count":matched_events.len(),"truncated":truncated,"input_truncated":input_truncated,"matches":matches,
        "side_effects":false,"mode":"ioc_preview"}),
    )
}

pub fn status_kind(store: &ModuleStore<'_>, kind: &str) -> Result<Value, String> {
    if !CONTENT_KINDS.contains(&kind) {
        return Err("Unknown content kind".into());
    }
    let Some(saved) = store.get("active").map_err(|e| e.to_string())? else {
        return Ok(json!({"available":false,"kind":kind,"trust":"none"}));
    };
    Ok(active_manifest(&saved, kind)
        .map(manifest_status)
        .unwrap_or_else(|| json!({"available":false,"kind":kind,"trust":"none"})))
}

pub fn status(store: &ModuleStore<'_>) -> Result<Value, String> {
    let Some(saved) = store.get("active").map_err(|e| e.to_string())? else {
        return Ok(json!({"available":false,"trust":"none","generations":{
            "ioc_feed":{"available":false,"kind":"ioc_feed","trust":"none"},
            "vulnerability_feed":{"available":false,"kind":"vulnerability_feed","trust":"none"}}}));
    };
    let mut generations = json!({});
    for kind in CONTENT_KINDS {
        generations[kind] = active_manifest(&saved, kind)
            .map(manifest_status)
            .unwrap_or_else(|| json!({"available":false,"kind":kind,"trust":"none"}));
    }
    let latest_kind = saved["latest_kind"]
        .as_str()
        .or_else(|| saved["kind"].as_str())
        .unwrap_or("");
    let mut latest = active_manifest(&saved, latest_kind)
        .map(manifest_status)
        .unwrap_or_else(|| json!({"available":false,"trust":"none"}));
    latest["generations"] = generations;
    Ok(latest)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn valid_unverified_generation_activates_and_invalid_candidate_preserves_it() {
        let dir = std::env::temp_dir().join(format!("symbiot-content-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let store = crate::store::EventStore::open(&dir.join("agent.db"), &"b".repeat(64)).unwrap();
        let good = json!({"schema_version":1,"kind":"ioc_feed","version":"1.2.3","generated_at":"2026-10-20T00:00:00Z","entries":[{"type":"ip","value":"203.0.113.9"}]});
        let active = import(&store.module(NS), "now", "unverified", &good).unwrap();
        assert_eq!(active["trust"], "unverified");
        let bad = json!({"schema_version":1,"kind":"ioc_feed","version":"1.2.4","generated_at":"2026-10-20T00:00:00Z","entries":[{"type":"ip","value":"not-an-ip"}]});
        assert!(import(&store.module(NS), "later", "unverified", &bad).is_err());
        assert_eq!(
            status(&store.module(NS)).unwrap()["generation"],
            active["generation"]
        );
        let _ = std::fs::remove_dir_all(dir);
    }
    #[test]
    fn ioc_and_vulnerability_generations_coexist_and_failed_import_preserves_both() {
        let dir =
            std::env::temp_dir().join(format!("symbiot-content-kinds-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let store = crate::store::EventStore::open(&dir.join("agent.db"), &"b".repeat(64)).unwrap();
        let module = store.module(NS);
        let ioc = json!({"schema_version":1,"kind":"ioc_feed","version":"1.0.0",
            "generated_at":"2026-10-20T00:00:00Z","entries":[{"type":"ip","value":"203.0.113.9"}]});
        let vuln = json!({"schema_version":1,"kind":"vulnerability_feed","version":"2.0.0",
            "generated_at":"2026-10-20T00:00:00Z","entries":[{"package":"demo",
            "ecosystem":"cargo","version_range":"<1.2.0","advisory":"GHSA-demo","severity":"high"}]});
        let first = import(&module, "t1", "unverified", &ioc).unwrap();
        let second = import(&module, "t2", "unverified", &vuln).unwrap();
        let combined = status(&module).unwrap();
        assert_eq!(combined["kind"], "vulnerability_feed");
        assert_eq!(
            combined["generations"]["ioc_feed"]["generation"],
            first["generation"]
        );
        assert_eq!(
            combined["generations"]["vulnerability_feed"]["generation"],
            second["generation"]
        );
        assert_eq!(
            status_kind(&module, "ioc_feed").unwrap()["generation"],
            first["generation"]
        );
        let preview = preview_ioc_matches(
            &module,
            &[json!({"event":{"id":"e1"},
            "destination":{"ip":"203.0.113.9"}})],
        )
        .unwrap();
        assert_eq!(preview["match_count"], 1);
        assert_eq!(preview["generation"], first["generation"]);
        let invalid = json!({"schema_version":1,"kind":"vulnerability_feed","version":"2.0.1",
            "generated_at":"2026-10-20T00:00:00Z","entries":[{"package":"demo",
            "ecosystem":"cargo","version_range":"<1.2.0","advisory":"GHSA-demo","severity":"severe"}]});
        assert!(import(&module, "t3", "unverified", &invalid).is_err());
        let preserved = status(&module).unwrap();
        assert_eq!(preserved["generations"], combined["generations"]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn legacy_single_manifest_survives_first_import_of_other_kind() {
        let dir =
            std::env::temp_dir().join(format!("symbiot-content-legacy-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let store = crate::store::EventStore::open(&dir.join("agent.db"), &"c".repeat(64)).unwrap();
        let module = store.module(NS);
        module
            .put(
                "active",
                &json!({"schema_version":1,"generation":"legacy-ioc",
            "kind":"ioc_feed","version":"1.0.0","trust":"unverified","entry_count":1,
            "generated_at":"2026-10-20T00:00:00Z","imported_at":"t0",
            "data":{"entries":[{"type":"ip","value":"192.0.2.2"}]}}),
            )
            .unwrap();
        assert_eq!(
            status_kind(&module, "ioc_feed").unwrap()["generation"],
            "legacy-ioc"
        );
        let vuln = json!({"schema_version":1,"kind":"vulnerability_feed","version":"1.0.0",
            "generated_at":"2026-10-20T00:00:00Z","entries":[]});
        import(&module, "t1", "unverified", &vuln).unwrap();
        let all = status(&module).unwrap();
        assert_eq!(all["generations"]["ioc_feed"]["generation"], "legacy-ioc");
        assert_eq!(all["generations"]["vulnerability_feed"]["available"], true);
        let preview = preview_ioc_matches(
            &module,
            &[json!({"event":{"id":"e1"},
            "source":{"ip":"192.0.2.2"}})],
        )
        .unwrap();
        assert_eq!(preview["match_count"], 1);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn active_unverified_iocs_match_replay_events_only_as_a_bounded_preview() {
        let dir =
            std::env::temp_dir().join(format!("symbiot-content-preview-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let store = crate::store::EventStore::open(&dir.join("agent.db"), &"f".repeat(64)).unwrap();
        let feed = json!({"schema_version":1,"kind":"ioc_feed","version":"1.2.3","generated_at":"2026-10-20T00:00:00Z","entries":[
            {"type":"ip","value":"203.0.113.9"},{"type":"domain","value":"BAD.example"},{"type":"sha256","value":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"},
            {"type":"ip","value":"198.51.100.4"},{"type":"ip","value":"203.0.113.6"},
            {"type":"domain","value":"url.example"},{"type":"sha256","value":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"}
        ]});
        import(&store.module(NS), "now", "unverified", &feed).unwrap();
        let events = vec![
            json!({"event":{"id":"e-1"},"destination":{"ip":"203.0.113.9"}}),
            json!({"event":{"id":"e-2"},"dns":{"question":{"name":"bad.example."}}}),
            json!({"event":{"id":"e-3"},"process":{"hash":{"sha256":"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"}}}),
            json!({"event":{"id":"e-4"},"destination":{"ip":"192.0.2.1"},"source":{"ip":"203.0.113.6"}}),
            json!({"event":{"id":"e-5"},"related":{"ip":["198.51.100.4"]}}),
            json!({"event":{"id":"e-6"},"url":{"domain":"URL.example."}}),
            json!({"event":{"id":"e-7"},"file":{"hash":{"sha256":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"}}}),
        ];
        let before = events.clone();
        let result = preview_ioc_matches(&store.module(NS), &events).unwrap();
        assert_eq!(result["trust"], "unverified");
        assert_eq!(result["match_count"], 7);
        assert_eq!(result["matched_event_count"], 7);
        assert_eq!(result["side_effects"], false);
        assert_eq!(events, before);
        assert_eq!(
            status(&store.module(NS)).unwrap()["generation"],
            result["generation"]
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn ioc_preview_caps_events_and_match_details_and_reports_truncation() {
        let dir = std::env::temp_dir().join(format!(
            "symbiot-content-preview-cap-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let store = crate::store::EventStore::open(&dir.join("agent.db"), &"a".repeat(64)).unwrap();
        let mut entries = Vec::new();
        let mut events = Vec::new();
        for n in 0..101 {
            let source = format!("198.51.100.{n}");
            let destination = format!("203.0.113.{n}");
            entries.push(json!({"type":"ip","value":source}));
            entries.push(json!({"type":"ip","value":destination}));
            events.push(json!({"event":{"id":format!("e-{n}")},"source":{"ip":source},"destination":{"ip":destination}}));
        }
        let feed = json!({"schema_version":1,"kind":"ioc_feed","version":"1.0.0","generated_at":"2026-10-20T00:00:00Z","entries":entries});
        import(&store.module(NS), "now", "unverified", &feed).unwrap();
        let result = preview_ioc_matches(&store.module(NS), &events).unwrap();
        assert_eq!(result["match_count"], 200);
        assert_eq!(result["event_count"], 100);
        assert_eq!(result["matches"].as_array().unwrap().len(), 100);
        assert_eq!(result["truncated"], true);
        assert_eq!(result["input_truncated"], true);
        let huge = vec![json!({"event":{"id":"huge"},"detail":"x".repeat(32*1024+1)})];
        let oversized = preview_ioc_matches(&store.module(NS), &huge).unwrap();
        assert_eq!(oversized["event_count"], 0);
        assert_eq!(oversized["oversized_event_count"], 1);
        assert_eq!(oversized["input_truncated"], true);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn configured_signature_verifies_before_activation_and_tampering_preserves_prior_generation() {
        use ed25519_dalek::{Signer, SigningKey};
        let dir =
            std::env::temp_dir().join(format!("symbiot-content-signed-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let store = crate::store::EventStore::open(&dir.join("agent.db"), &"e".repeat(64)).unwrap();
        let module = store.module(NS);
        let signer = SigningKey::from_bytes(&[7u8; 32]);
        let hex = |bytes: &[u8]| bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
        let mut keys = BTreeMap::new();
        keys.insert("owner".to_owned(), hex(signer.verifying_key().as_bytes()));
        let mut bundle = json!({"schema_version":1,"kind":"ioc_feed","version":"1.0.0",
            "generated_at":"2026-10-20T00:00:00Z","entries":[{"type":"domain","value":"example.org"}]});
        let mut message = SIGNING_DOMAIN.to_vec();
        message.extend(serde_json::to_vec(&bundle).unwrap());
        bundle["signature"] = json!({"algorithm":"ed25519","key_id":"owner",
            "value":hex(&signer.sign(&message).to_bytes())});
        assert!(import_with_keys(&module, "now", "verified", &bundle, &BTreeMap::new()).is_err());
        let imported = import_with_keys(&module, "now", "verified", &bundle, &keys).unwrap();
        assert_eq!(imported["trust"], "verified");
        assert_eq!(imported["signing_key_id"], "owner");
        let generation = imported["generation"].clone();
        bundle["entries"][0]["value"] = json!("tampered.example");
        assert!(import_with_keys(&module, "later", "verified", &bundle, &keys).is_err());
        assert_eq!(
            status_kind(&module, "ioc_feed").unwrap()["generation"],
            generation
        );
        // The owner may import signed but untrusted bytes explicitly as unverified.
        assert_eq!(
            import_with_keys(&module, "later", "unverified", &bundle, &keys).unwrap()["trust"],
            "unverified"
        );
        assert_eq!(
            status_kind(&module, "ioc_feed").unwrap()["trust"],
            "unverified"
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn import_rejects_invalid_calendar_time_and_unknown_bundle_fields() {
        let dir =
            std::env::temp_dir().join(format!("symbiot-content-schema-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let store = crate::store::EventStore::open(&dir.join("agent.db"), &"d".repeat(64)).unwrap();
        let module = store.module(NS);
        let mut feed = json!({"schema_version":1,"kind":"ioc_feed","version":"1.0.0",
            "generated_at":"2026-02-29T00:00:00Z","entries":[]});
        assert!(import(&module, "now", "unverified", &feed).is_err());
        feed["generated_at"] = json!("2024-02-29T23:59:59Z");
        assert!(import(&module, "now", "unverified", &feed).is_ok());
        let active = status(&module).unwrap()["generation"].clone();
        feed["extra"] = json!("unexpected");
        assert!(import(&module, "later", "unverified", &feed).is_err());
        assert_eq!(status(&module).unwrap()["generation"], active);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn refuses_unverified_omission_unknown_signatures_and_oversize() {
        let dir =
            std::env::temp_dir().join(format!("symbiot-content-invalid-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let store = crate::store::EventStore::open(&dir.join("agent.db"), &"c".repeat(64)).unwrap();
        let minimal = json!({"schema_version":1,"kind":"ioc_feed","version":"1.0.0","generated_at":"2026-10-20T00:00:00Z","entries":[]});
        assert!(import(&store.module(NS), "t", "verified", &minimal).is_err());
        assert!(import(&store.module(NS), "t", "", &minimal).is_err());
        let oversized = json!({"blob":"x".repeat(MAX_CONTENT_BYTES+1)});
        assert!(import(&store.module(NS), "t", "unverified", &oversized).is_err());
        let _ = std::fs::remove_dir_all(dir);
    }
}

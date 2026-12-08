//! Normalization — `03-agent/03-event-pipeline/normalization`, behaviours 1, 2,
//! 3, 4 and 5 (6 and 7 are the store and the subscription fan-out, which own
//! the batching and publishing).

use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};

/// Behaviour 1's required producer fields.
pub const REQUIRED: [&str; 6] = [
    "@timestamp", "event.kind", "event.category", "event.type", "event.action",
    "event.module",
];

/// Behaviour 5: events over 64 KB are truncated field by field, longest first.
pub const MAX_EVENT_BYTES: usize = 64 * 1024;

/// event-schema.md §2's category → allowed types. An unknown pair is rejected,
/// not coerced (behaviour 3).
pub fn allowed_types(category: &str) -> Option<&'static [&'static str]> {
    Some(match category {
        "process" => &["start", "end", "change"],
        "network" => &["connection", "start", "end", "denied", "allowed"],
        "dns" => &["protocol", "info"],
        "file" => &["creation", "change", "deletion", "access", "info"],
        "syscall" => &["info", "change", "admin"],
        "device" => &["connection", "end", "access", "denied"],
        "authentication" => &["start", "end", "info"],
        "iam" => &["user", "group", "change", "admin"],
        "package" => &["installation", "deletion", "info"],
        "configuration" => &["change", "info"],
        "vulnerability" => &["info"],
        "secret" => &["info"],
        "malware" => &["info", "denied"],
        "host" => &["info", "change"],
        "container" => &["start", "end", "change", "info"],
        "log" => &["info"],
        "web" => &["access", "denied", "change"],
        "ml" => &["info"],
        "action" => &["start", "end", "denied", "change"],
        "ai" => &["info", "start", "end"],
        "agent" => &["start", "end", "change", "error"],
        "cloud" => &["info"],
        _ => return None,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reject {
    MissingField { field: &'static str },
    UnknownCategory { category: String },
    UnknownType { category: String, etype: String },
}

impl std::fmt::Display for Reject {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Reject::MissingField { field } => write!(f, "missing required field {field}"),
            Reject::UnknownCategory { category } => {
                write!(f, "unknown event.category \"{category}\"")
            }
            Reject::UnknownType { category, etype } => {
                write!(f, "\"{etype}\" is not a valid event.type for category \"{category}\"")
            }
        }
    }
}

/// Per-module rejection counts (behaviour 1).
#[derive(Debug, Default)]
pub struct RejectCounts {
    pub by_module: BTreeMap<String, u64>,
    pub total: u64,
}

/// Behaviour 4: the paths the safety-net redaction pass must not touch.
///
/// These are the envelope and the redaction ledger itself. Scanning them would
/// be pointless (an id, a hostname and an RFC 3339 timestamp cannot hold a
/// secret shape) and actively harmful for `symbiot.redactions`: that array
/// holds the *reasons* previous redactions fired, and masking a reason would
/// destroy the record of what was removed, which is the one thing behaviour 4
/// exists to keep.
fn is_envelope_path(pointer: &str) -> bool {
    pointer == "/@timestamp"
        || ["/event/","/agent/","/host/","/schema/"].iter().any(|prefix|pointer.starts_with(prefix))
        || pointer == "/symbiot/redactions" || pointer.starts_with("/symbiot/redactions/")
}

pub struct Normalizer {
    agent_id: String,
    agent_version: String,
    hostname: String,
    /// Behaviour 2: monotonic and **persisted across restarts**, so it is
    /// seeded from the store rather than starting at 1.
    sequence: AtomicU64,
    rejects: std::sync::Mutex<RejectCounts>,
    /// Behaviour 4: how many redactions the safety net caught that the
    /// producer had already missed, per producing module. This is a bug
    /// report about that module, not a statistic: a module whose count is
    /// non-zero is shipping secrets into the pipeline and relying on the net.
    late: std::sync::Mutex<RejectCounts>,
    /// `(millisecond, last random half)` for MONOTONIC ULIDs.
    ulid: std::sync::Mutex<(u64, u128)>,
    rules: std::sync::RwLock<crate::redact::Rules>,
}

fn get_path<'a>(v: &'a Value, path: &str) -> Option<&'a Value> {
    let mut cur = v;
    for part in path.split('.') {
        cur = cur.get(part)?;
    }
    Some(cur)
}

/// Crockford base32, the ULID alphabet.
const A32: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

fn b32(mut v: u128, n: usize) -> String {
    let mut out = vec![b'0'; n];
    for i in (0..n).rev() {
        out[i] = A32[(v % 32) as usize];
        v /= 32;
    }
    String::from_utf8(out).expect("base32 is ascii")
}

/// Milliseconds since the Unix epoch, for the ULID timestamp half.
fn unix_millis() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

const ULID_RAND_MAX: u128 = (1u128 << 80) - 1;

/// 80 bits for the ULID's random half, seeded once per millisecond.
fn seed80(seq: u64, ms: u64) -> u128 {
    let mut h = (seq as u128) << 64 | ms as u128;
    h ^= h >> 33;
    h = h.wrapping_mul(0xFF51_AFD7_ED55_8CCD_FF51_AFD7_ED55_8CCD);
    h ^= h >> 29;
    // Leave headroom so a burst inside one millisecond cannot wrap.
    (h & ULID_RAND_MAX) >> 24
}

impl Normalizer {
    pub fn new(
        agent_id: impl Into<String>,
        agent_version: impl Into<String>,
        hostname: impl Into<String>,
        start_sequence: u64,
    ) -> Self {
        Self {
            agent_id: agent_id.into(),
            agent_version: agent_version.into(),
            hostname: hostname.into(),
            sequence: AtomicU64::new(start_sequence),
            rejects: std::sync::Mutex::new(RejectCounts::default()),
            late: std::sync::Mutex::new(RejectCounts::default()),
            ulid: std::sync::Mutex::new((0, 0)),
            rules: std::sync::RwLock::new(crate::redact::Rules::compile(&[]).expect("built-in rules")),
        }
    }

    /// The MONOTONIC ULID variant: inside the same millisecond the random half
    /// is incremented rather than redrawn.
    ///
    /// A plain ULID is only ordered to millisecond granularity, and this Agent
    /// can emit hundreds of events in one millisecond under load — so plain
    /// ULIDs would sort arbitrarily within a burst. Since `event.id` is the
    /// store's primary key and the thing a reader sorts by, "ordered by id" has
    /// to mean "ordered by when it happened" at every rate, not just at low
    /// ones.
    fn next_ulid_parts(&self, seq: u64) -> (u64, u128) {
        let now = unix_millis();
        let mut g = self.ulid.lock().expect("ulid");
        if now > g.0 {
            *g = (now, seed80(seq, now));
        } else {
            // Same millisecond (or a clock that went backwards — in which case
            // keeping the previous millisecond preserves ordering rather than
            // emitting ids that travel back in time).
            g.1 = g.1.wrapping_add(1) & ULID_RAND_MAX;
        }
        (g.0, g.1)
    }

    pub fn set_rules(&self,rules:crate::redact::Rules){*self.rules.write().expect("redaction rules")=rules;}
    /// Metadata caches also persist producer fields. Mask them before they
    /// leave capture, while retaining the normalizer's final safety-net pass.
    pub fn redact_producer(&self,event:&mut Value){
        if event.get("symbiot").is_none(){event["symbiot"]=json!({"redactions":[]});}
        let module=event["event"]["module"].as_str().unwrap_or("unknown").to_owned();
        self.redact_fields(event,&module,"producer_redaction",false);
    }
    pub fn rejects(&self) -> (u64, BTreeMap<String, u64>) {
        let g = self.rejects.lock().expect("rejects");
        (g.total, g.by_module.clone())
    }

    /// Behaviour 4's counter: `(total, per producing module)` of redactions the
    /// safety net had to make because the producer did not.
    pub fn late_redactions(&self) -> (u64, BTreeMap<String, u64>) {
        let g = self.late.lock().expect("late_redactions");
        (g.total, g.by_module.clone())
    }

    pub fn next_sequence(&self) -> u64 {
        self.sequence.load(Ordering::Relaxed) + 1
    }

    /// Normalize one producer event, or reject it.
    pub fn normalize(&self, mut raw: Value, now_rfc3339: &str) -> Result<Value, Reject> {
        // Behaviour 1: required fields. Checked before anything is assigned, so
        // a rejected event never gets an id or burns a sequence number.
        for field in REQUIRED {
            if get_path(&raw, field).map_or(true, |v| v.is_null()) {
                self.count_reject(&raw);
                return Err(Reject::MissingField { field });
            }
        }

        let category = get_path(&raw, "event.category")
            .and_then(|v| v.as_str()).unwrap_or("").to_string();
        let etype = get_path(&raw, "event.type")
            .and_then(|v| v.as_str()).unwrap_or("").to_string();

        // Behaviour 3: an unknown pair is rejected, NOT coerced. Coercing would
        // put an event in the store under a category nothing queries.
        match allowed_types(&category) {
            None => {
                self.count_reject(&raw);
                return Err(Reject::UnknownCategory { category });
            }
            Some(types) if !types.contains(&etype.as_str()) => {
                self.count_reject(&raw);
                return Err(Reject::UnknownType { category, etype });
            }
            Some(_) => {}
        }

        // Behaviour 2: assign the envelope.
        let seq = self.sequence.fetch_add(1, Ordering::Relaxed) + 1;
        // A ULID is a 48-bit millisecond timestamp (10 chars) then 80 bits of
        // randomness (16 chars). The timestamp half must be the REAL time, or
        // the id is 26 Crockford characters that merely look like a ULID:
        // nothing can decode when it happened, and two Agents' ids do not
        // interleave in time order. An earlier version derived it from the
        // sequence number, which sorted correctly by accident and decoded to
        // 1970.
        let (ms, rand) = self.next_ulid_parts(seq);
        let id = format!("{}{}", b32(ms as u128, 10), b32(rand, 16));

        let obj = raw.as_object_mut().expect("event is an object");
        let ev = obj
            .entry("event")
            .or_insert_with(|| Value::Object(Map::new()))
            .as_object_mut()
            .expect("event.* is a table");
        ev.insert("id".into(), json!(id));
        ev.insert("sequence".into(), json!(seq));
        ev.insert("ingested".into(), json!(now_rfc3339));
        if !ev.contains_key("outcome") {
            ev.insert("outcome".into(), json!("unknown"));
        }

        obj.insert("schema".into(), json!({"version": "1.0"}));
        obj.insert(
            "agent".into(),
            json!({"id": self.agent_id, "version": self.agent_version}),
        );
        obj.insert("host".into(), json!({"hostname": self.hostname}));
        obj.entry("symbiot")
            .or_insert_with(|| json!({"redactions": []}));
        if obj["symbiot"].get("redactions").is_none() {
            obj["symbiot"]
                .as_object_mut()
                .expect("symbiot is a table")
                .insert("redactions".into(), json!([]));
        }

        // Behaviour 4: the Redactor runs again, on every event, before
        // storage. It runs BEFORE the size cap below and not after, because
        // truncating first can cut a secret in half and leave the first half
        // in the store — the scanner would then find nothing to redact and the
        // event would be filed as clean.
        let module = get_path(&raw, "event.module")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
            .to_string();
        self.safety_net_redaction(&mut raw, &module);

        // Behaviour 5: truncate over 64 KB, longest text field first, and tag.
        truncate_to_fit(&mut raw);
        Ok(raw)
    }

    /// Behaviour 4: re-scan every non-envelope string and record anything the
    /// producer left in.
    ///
    /// Anything this pass finds is by definition *new*: a value the producer
    /// had already redacted carries `redact::MASK` in place of the secret, and
    /// the mask contains no secret shape, so re-scanning a correctly redacted
    /// event finds nothing and counts nothing. That is what makes the count
    /// meaningful rather than a tally of the same redaction twice.
    fn safety_net_redaction(&self,event:&mut Value,module:&str){self.redact_fields(event,module,"late_redaction",true);}
    fn redact_fields(&self, event: &mut Value, module: &str, stage:&str, late:bool) {
        let rules=self.rules.read().expect("redaction rules");
        let mut paths = Vec::new();
        string_paths(event, &mut paths);

        let mut new_records: Vec<Value> = Vec::new();
        for (pointer, path, _len) in &paths {
            if is_envelope_path(pointer) {
                continue;
            }
            let Some(Value::String(original)) = event.pointer(pointer).cloned() else {
                continue;
            };
            let (clean, found) = rules.redact_str(path, &original);
            if found.is_empty() {
                continue;
            }
            set_string(event, pointer, clean);
            for r in found {
                new_records.push(json!({
                    "field": r.field,
                    "reason": r.reason,
                    // The tag behaviour 4 names. It is on the record rather
                    // than on the event because one event can carry both a
                    // redaction the producer made and one the net made, and a
                    // single event-level flag could not tell them apart.
                    "stage": stage,
                }));
            }
        }
        if new_records.is_empty() {
            return;
        }

        let n = new_records.len() as u64;
        if let Some(Value::Array(ledger)) = event
            .get_mut("symbiot")
            .and_then(|s| s.as_object_mut())
            .map(|m| m.entry("redactions").or_insert_with(|| json!([])))
        {
            ledger.extend(new_records);
        }

        if !late{return;}
        let mut g = self.late.lock().expect("late_redactions");
        *g.by_module.entry(module.to_string()).or_insert(0) += n;
        g.total += n;
    }

    fn count_reject(&self, raw: &Value) {
        let module = get_path(raw, "event.module")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
            .to_string();
        let mut g = self.rejects.lock().expect("rejects");
        *g.by_module.entry(module).or_insert(0) += 1;
        g.total += 1;
    }
}

/// JSON pointers locate strings without interpreting captured object keys.
/// The human-readable field label is separate: dots/brackets in an object key
/// must not redirect redaction to a different value, and arrays need real indices.
fn string_paths(v: &Value, out: &mut Vec<(String,String,usize)>) {
    fn visit(v:&Value,pointer:&str,label:&str,out:&mut Vec<(String,String,usize)>){
        match v {
            Value::String(s)=>out.push((pointer.into(),label.into(),s.len())),
            Value::Object(m)=>for(k,value)in m {
                let escaped=k.replace('~',"~0").replace('/',"~1");
                let next=if k.contains(['.','[',']']){format!("{label}[{}]",serde_json::to_string(k).expect("string"))}else if label.is_empty(){k.clone()}else{format!("{label}.{k}")};
                visit(value,&format!("{pointer}/{escaped}"),&next,out);
            },
            Value::Array(a)=>for(i,value)in a.iter().enumerate(){visit(value,&format!("{pointer}/{i}"),&format!("{label}[{i}]"),out);},
            _=>{}
        }
    }
    visit(v,"","",out);
}

fn set_string(v: &mut Value, pointer: &str, new: String) {
    if let Some(value)=v.pointer_mut(pointer){*value=Value::String(new);}
}

/// Behaviour 5: truncate field by field, longest text first, and tag the event.
pub fn truncate_to_fit(event: &mut Value) -> bool {
    let size = |e: &Value| serde_json::to_vec(e).map(|v| v.len()).unwrap_or(0);
    if size(event) <= MAX_EVENT_BYTES {
        return false;
    }
    // Tag FIRST, then shrink. The tag is ~20 bytes, and adding it after the
    // loop pushed a just-fitting event back over the limit — the bug this
    // ordering fixes. Anything that grows the event has to be counted by the
    // measurement that decides when to stop.
    let tags = event
        .get_mut("symbiot")
        .and_then(|s| s.as_object_mut())
        .map(|m| m.entry("tags").or_insert_with(|| json!([])));
    if let Some(Value::Array(t)) = tags {
        if !t.iter().any(|x| x == "truncated") {
            t.push(json!("truncated"));
        }
    }

    let mut paths = Vec::new();
    string_paths(event, &mut paths);
    paths.sort_by(|a, b| b.2.cmp(&a.2));

    const SUFFIX: &str = "…[truncated]";
    const MIN_KEEP: usize = 16;

    for (pointer, _path, _len) in paths {
        if size(event) <= MAX_EVENT_BYTES {
            break;
        }
        // Never truncate the envelope fields the contract requires — an event
        // that fits but has lost its category is worse than one that is large.
        if is_envelope_path(&pointer) { continue; }
        let Some(Value::String(original)) = event.pointer(&pointer).cloned() else { continue };
        if original.len() <= MIN_KEEP {
            continue;
        }

        // Shrink this field until the event fits or the field is at its floor.
        // Computing a single target length from the excess was off by a few
        // bytes once the suffix and JSON escaping were counted, so this
        // measures rather than predicts, and therefore cannot be off by any.
        let mut keep = original.len();
        loop {
            let over = size(event).saturating_sub(MAX_EVENT_BYTES);
            if over == 0 || keep <= MIN_KEEP {
                break;
            }
            keep = keep.saturating_sub(over + SUFFIX.len() + 8).max(MIN_KEEP);
            let mut cut: String = original.chars().take(keep).collect();
            cut.push_str(SUFFIX);
            set_string(event, &pointer, cut);
        }
    }

    true
}

/// Now, as the RFC 3339 string every record in this Agent is stamped with.
///
/// Hand-rolled civil-from-days rather than a date crate: the Agent has no
/// time dependency and this is the only place it needs one. It lived in
/// `bin/symbiotd.rs` until the write path needed the same clock — two copies
/// would be two clocks that can disagree about one event.
pub fn now_rfc3339() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let d = SystemTime::now().duration_since(UNIX_EPOCH).expect("clock");
    let secs = d.as_secs() as i64;
    let us = d.subsec_micros();
    let days = secs / 86_400;
    let rem = secs % 86_400;
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dd = doy - (153 * mp + 2) / 5 + 1;
    let mm = if mp < 10 { mp + 3 } else { mp - 9 };
    let yy = if mm <= 2 { y + 1 } else { y };
    format!("{yy:04}-{mm:02}-{dd:02}T{:02}:{:02}:{:02}.{us:06}Z",
            rem / 3600, (rem % 3600) / 60, rem % 60)
}

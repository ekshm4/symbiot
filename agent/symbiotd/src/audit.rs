//! Audit log — `03-agent/04-action-executor/audit-log`.
//!
//! The record of what was done to this machine and who asked. It is
//! append-only and hash-chained, so a record cannot be altered or removed
//! without the chain saying so — which is the whole value: an audit log that
//! can be quietly edited is a log that proves nothing.
//!
//! P6 applies here too, and the ordering matters: inputs are redacted BEFORE
//! the hash is computed, so the chain covers exactly what is stored.

use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

/// Behaviour 5's page cap.
pub const MAX_PAGE: usize = 1_000;

/// The genesis hash. A fixed, recognisable value rather than zeros, so a
/// chain that starts in the wrong place is visible.
pub const GENESIS: &str = "0000000000000000000000000000000000000000000000000000000000000000";

/// Canonical JSON: object keys sorted, no insignificant whitespace.
///
/// The chain is only verifiable if two implementations agree byte for byte on
/// what was hashed. `serde_json::Map` is a BTreeMap under the default
/// features, so iteration is already sorted; this walks nested values to be
/// explicit about it rather than relying on that remaining true.
pub fn canonical(v: &Value) -> String {
    match v {
        Value::Object(m) => {
            // `serde_json::Map` is a BTreeMap unless the `preserve_order`
            // feature is on, so today this sort is a no-op and no test can
            // distinguish it — a mutation run confirmed that. It stays
            // because `preserve_order` can arrive through a transitive
            // dependency nobody here chose, and the day it does, every audit
            // record written before it would stop verifying.
            let mut keys: Vec<&String> = m.keys().collect();
            keys.sort();
            let inner: Vec<String> = keys
                .iter()
                .map(|k| format!("{}:{}", json!(k), canonical(&m[*k])))
                .collect();
            format!("{{{}}}", inner.join(","))
        }
        Value::Array(a) => {
            let inner: Vec<String> = a.iter().map(canonical).collect();
            format!("[{}]", inner.join(","))
        }
        other => other.to_string(),
    }
}

/// Behaviour 2: `SHA-256(prev_hash || canonical_json(record_without_hash))`.
pub fn hash_record(prev_hash: &str, record: &Value) -> String {
    let mut without = record.clone();
    if let Some(o) = without.as_object_mut() {
        o.remove("hash");
    }
    let mut h = Sha256::new();
    h.update(prev_hash.as_bytes());
    h.update(canonical(&without).as_bytes());
    let out = h.finalize();
    out.iter().map(|b| format!("{b:02x}")).collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerifyResult {
    Ok,
    /// Behaviour 3: the FIRST broken record, by index and id.
    Broken { index: usize },
}

/// The kinds of thing behaviour 1 says must each write exactly one record.
pub const AUDITED_KINDS: [&str; 6] = [
    "tool_invoke",
    "plan_state",
    "confirmation",
    "config_change",
    "pairing",
    "ai_record",
];

#[derive(Default)]
pub struct AuditLog {
    records: Vec<Value>,
    /// Behaviour 4: the hash of the last record removed by retention, so the
    /// chain can still be followed across a pruned segment.
    pruned_to: Option<String>,
}

impl AuditLog {
    /// Load records that came from storage.
    ///
    /// This is what `verify` is actually for: records written by `append` in
    /// this process cannot be broken, so a chain is only ever worth checking
    /// once it has been read back from disk. Without this there was no way
    /// to verify a loaded chain at all — and no way to test that `verify`
    /// reports the FIRST break rather than the last, because a log built
    /// only through `append` can never hold two.
    pub fn from_records(records: Vec<Value>, pruned_to: Option<String>) -> Self {
        Self { records, pruned_to }
    }

    pub fn records(&self) -> &[Value] {
        &self.records
    }

    /// Write the chain to the encrypted store.
    ///
    /// One row per record, keyed by `nnnnnnnn` so `keys()` returns them in
    /// chain order — the ORDER is load-bearing here in a way it is not for
    /// alerts. Each record's hash covers the one before it, so reading them
    /// back in the wrong order breaks the chain, and a broken chain is
    /// indistinguishable from tampering. Zero-padded for that reason: `10`
    /// sorts before `9` as a string.
    ///
    /// Append-only, and that is the point of a hash chain: this writes the
    /// rows that are not there yet and never rewrites one. `audit.query`
    /// serves reads and `tool-api.md` §1 says it plainly — "read-only; no
    /// delete/edit method exists".
    pub fn save(&self, store: &crate::store::ModuleStore<'_>) -> Result<(), crate::store::StoreError> {
        let have = store.keys().unwrap_or_default().len();
        // `pruned_to` is a key, not a record, so it is not part of the count.
        let have = have.saturating_sub(usize::from(self.pruned_to.is_some()));
        for (i, r) in self.records.iter().enumerate().skip(have) {
            store.put(&format!("{i:08}"), r)?;
        }
        if let Some(h) = &self.pruned_to {
            store.put("pruned_to", &serde_json::json!(h))?;
        }
        Ok(())
    }

    /// Replace the stored chain with the one in memory.
    ///
    /// Needed after a prune, and only after a prune. `save` appends by
    /// COUNT — it writes the rows that are not there yet — so once records
    /// have been removed from the front, every surviving record's index has
    /// shifted and appending would key them wrongly. Clearing first is the
    /// only correct answer, and it is cheap because pruning is rare.
    ///
    /// Not a general-purpose writer: `save` is what the pipeline calls on
    /// every turn, and using this instead would rewrite the whole log each
    /// time — which for an append-only chain is both wasteful and the one
    /// operation that could lose it.
    pub fn rewrite(&self, store: &crate::store::ModuleStore<'_>) -> Result<(), crate::store::StoreError> {
        for k in store.keys().unwrap_or_default() {
            store.delete(&k)?;
        }
        self.save(store)
    }

    /// Prune down to `keep` records, chain-safely.
    ///
    /// Returns the `segment_pruned` marker when anything was removed, so the
    /// caller can emit it as an event — retention happening silently is how a
    /// user discovers their evidence is gone by needing it.
    ///
    /// The marker is what makes this safe: `prune_oldest` records the last
    /// pruned hash and chains the marker from it, so the surviving log still
    /// verifies end to end. A raw `DELETE FROM audit WHERE ts < …` would not,
    /// and the next startup would report the chain as broken — which is
    /// retention doing its job and the Agent calling it tampering.
    pub fn prune_to(&mut self, keep: usize, now: &str) -> Option<Value> {
        if self.records.len() <= keep {
            return None;
        }
        self.prune_oldest(self.records.len() - keep, now)
    }

    /// Read the chain back.
    ///
    /// A row that no longer parses STOPS the load rather than being skipped.
    /// Skipping one would renumber everything after it and report a chain
    /// that verifies — which is the one answer this must never give about a
    /// log with a hole in it. The records up to the hole are returned, and
    /// `verify` then has a chain it can actually vouch for.
    pub fn load(store: &crate::store::ModuleStore<'_>) -> Self {
        let mut records = Vec::new();
        let mut pruned_to = None;
        let mut keys = store.keys().unwrap_or_default();
        keys.sort();
        for k in keys {
            if k == "pruned_to" {
                pruned_to = store.get(&k).ok().flatten().and_then(|v| v.as_str().map(String::from));
                continue;
            }
            match store.get(&k) {
                Ok(Some(r)) if r["hash"].is_string() => records.push(r),
                // A hole, not a bad apple. Stop here.
                _ => break,
            }
        }
        Self { records, pruned_to }
    }

    pub fn len(&self) -> usize {
        self.records.len()
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    pub fn last_hash(&self) -> String {
        self.records
            .last()
            .and_then(|r| r["hash"].as_str())
            .map(str::to_owned)
            .or_else(|| self.pruned_to.clone())
            .unwrap_or_else(|| GENESIS.to_string())
    }

    /// Append one record. There is no update and no delete: behaviour 4 says
    /// no tool or method can change a record, and the way to guarantee that
    /// is not to write one.
    ///
    /// `redact` is applied BEFORE hashing, so the chain covers what is
    /// actually stored. Hashing first and redacting after would make every
    /// record fail verification.
    pub fn append(&mut self, kind: &str, subject: &str, actor: &str, now: &str, details: Value) -> Value {
        let redacted = redact_details(&details);
        let mut rec = json!({
            "id": format!("audit-{}", self.records.len() + 1),
            "at": now,
            "kind": kind,
            "subject": subject,
            "actor": actor,
            "details": redacted,
            "prev_hash": self.last_hash(),
        });
        let h = hash_record(&self.last_hash(), &rec);
        rec["hash"] = json!(h);
        self.records.push(rec.clone());
        rec
    }

    /// Behaviour 3: recompute the chain, reporting the FIRST break.
    pub fn verify(&self) -> VerifyResult {
        let mut prev = self.pruned_to.clone().unwrap_or_else(|| GENESIS.to_string());
        for (i, r) in self.records.iter().enumerate() {
            // Only the hash is checked. Comparing the stored `prev_hash`
            // field as well was redundant: the field is part of what the
            // hash covers, so a record whose field was altered already fails
            // here, and a record moved in the chain is hashed against a
            // different `prev` and fails too. A mutation run proved the
            // extra check unreachable by removing it with no test failing.
            if hash_record(&prev, r) != r["hash"].as_str().unwrap_or_default() {
                return VerifyResult::Broken { index: i };
            }
            prev = r["hash"].as_str().unwrap_or_default().to_string();
        }
        VerifyResult::Ok
    }

    /// WHICH half of the chain failed, for a reader who has to act on it.
    ///
    /// `verify` deliberately checks only the hash: the stored `prev_hash`
    /// field is part of what the hash covers, so checking it separately is
    /// unreachable for DETECTION — a mutation run proved that by deleting the
    /// extra check with no test failing.
    ///
    /// It is not redundant for DIAGNOSIS, which is a different question. Once
    /// a record is known broken, comparing its `prev_hash` against the hash
    /// it should follow says whether the record's own content was altered
    /// ("content") or whether it was moved, or a record before it removed
    /// ("link"). Those are different incidents and they call for different
    /// responses, so `ChainStatus.reason` in the App carries the answer
    /// rather than leaving a reader to work it out from two hashes.
    pub fn break_kind(&self, v: VerifyResult) -> Option<&'static str> {
        let VerifyResult::Broken { index } = v else { return None };
        let r = self.records.get(index)?;
        let expected = if index == 0 {
            self.pruned_to.clone().unwrap_or_else(|| GENESIS.to_string())
        } else {
            self.records[index - 1]["hash"].as_str().unwrap_or_default().to_string()
        };
        Some(if r["prev_hash"].as_str().unwrap_or_default() == expected {
            "content"
        } else {
            "link"
        })
    }

    /// How many records verified before the first break — every record when
    /// the chain is sound.
    ///
    /// The App needs it to tell "every record verified" apart from "there
    /// were no records". A tick shown over an empty log proves nothing, and a
    /// verifier whose only answer is a tick is worse than none: it is a false
    /// assurance about the one log that exists to be evidence.
    pub fn checked(&self, v: VerifyResult) -> usize {
        match v {
            VerifyResult::Ok => self.records.len(),
            VerifyResult::Broken { index } => index,
        }
    }

    pub fn broken_id(&self, v: VerifyResult) -> Option<String> {
        match v {
            VerifyResult::Ok => None,
            VerifyResult::Broken { index } => self
                .records
                .get(index)
                .and_then(|r| r["id"].as_str())
                .map(str::to_owned),
        }
    }

    /// Behaviour 4: retention removes whole oldest SEGMENTS and records a
    /// `segment_pruned` marker carrying the last pruned hash.
    ///
    /// Whole segments, not individual records, because removing one record
    /// from the middle would break the chain for every record after it —
    /// which is indistinguishable from tampering.
    pub fn prune_oldest(&mut self, count: usize, now: &str) -> Option<Value> {
        if count == 0 || count > self.records.len() {
            return None;
        }
        let last = self.records[count - 1]["hash"].as_str().unwrap_or("").to_string();
        self.records.drain(..count);
        self.pruned_to = Some(last.clone());
        // The marker is itself a record, chained from the last pruned hash,
        // so the surviving chain verifies end to end.
        Some(self.append(
            "segment_pruned",
            "audit",
            "system",
            now,
            json!({"records_removed": count, "last_pruned_hash": last}),
        ))
    }

    /// Behaviour 5: filter by time, actor type, kind and subject, newest
    /// first, capped.
    pub fn query(
        &self,
        since: Option<&str>,
        until: Option<&str>,
        actor: Option<&str>,
        kind: Option<&str>,
        subject: Option<&str>,
        limit: usize,
    ) -> Vec<Value> {
        let mut out: Vec<Value> = self
            .records
            .iter()
            .filter(|r| since.is_none_or(|s| r["at"].as_str().unwrap_or("") >= s))
            .filter(|r| until.is_none_or(|u| r["at"].as_str().unwrap_or("") <= u))
            // Actor TYPE, so "human" matches "human:ek" — the type is what a
            // reviewer filters by, and the identity is in the record.
            .filter(|r| {
                actor.is_none_or(|a| {
                    let got = r["actor"].as_str().unwrap_or("");
                    got == a || got.starts_with(&format!("{a}:"))
                })
            })
            .filter(|r| kind.is_none_or(|k| r["kind"].as_str() == Some(k)))
            .filter(|r| subject.is_none_or(|s| r["subject"].as_str() == Some(s)))
            .cloned()
            .collect();
        out.reverse(); // newest first
        out.truncate(limit.clamp(1, MAX_PAGE));
        out
    }
}

/// Behaviour 6: redact before write. Reuses the Agent's own redactor, so the
/// audit log and the event store mean the same thing by "secret".
fn redact_details(details: &Value) -> Value {
    match details {
        Value::String(s) => {
            let (out, _) = crate::redact::redact_str("audit.details", s);
            Value::String(out)
        }
        Value::Array(a) => Value::Array(a.iter().map(redact_details).collect()),
        Value::Object(m) => {
            let mut out = Map::new();
            for (k, v) in m {
                // A key whose NAME says secret has its value masked whatever
                // the value looks like: `{"password": "hunter2"}` has nothing
                // about it a pattern would catch.
                if crate::redact::header_is_secret(k) || name_looks_secret(k) {
                    out.insert(k.clone(), json!(crate::redact::MASK));
                } else {
                    out.insert(k.clone(), redact_details(v));
                }
            }
            Value::Object(out)
        }
        other => other.clone(),
    }
}

fn name_looks_secret(name: &str) -> bool {
    let u = name.to_uppercase();
    ["SECRET", "TOKEN", "PASSWORD", "PASSWD", "API_KEY", "PRIVATE", "CREDENTIAL"]
        .iter()
        .any(|p| u.contains(p))
}

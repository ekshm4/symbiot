//! Explain this — `02-backend/02-ai-engine/explain-this`.
//!
//! Three parts: what happened, why it matters, what to do. The hard part is
//! not the prose, it is being honest: the AI explains a finding that a RULE or
//! a MODEL made, and it must say so, because a user who thinks the AI found
//! the problem will trust the AI's judgement about it.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

/// Behaviour 1's three parts, kept as separate fields rather than one blob so
/// the UI cannot render two of them and drop the third.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Explanation {
    pub what: String,
    pub why: String,
    pub todo: String,
    /// Behaviour 2: which detector actually found this, and its type.
    pub detector: Detector,
    /// Behaviour 3: evidence the retention window has already deleted.
    pub missing_evidence: Vec<String>,
    /// The read tools consulted, so an explanation can be traced.
    pub evidence_used: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Detector {
    /// `rule` | `ml` | `module`
    pub kind: String,
    pub id: String,
    pub version: String,
}

impl Detector {
    /// Behaviour 2's sentence. Built here rather than written into a prompt so
    /// a model cannot paraphrase it into something softer.
    pub fn attribution(&self) -> String {
        let who = match self.kind.as_str() {
            "rule" => format!("a rule ({})", self.id),
            "ml" => format!("a model ({} {})", self.id, self.version),
            "module" => format!("the {} module", self.id),
            other => format!("a {other} detector ({})", self.id),
        };
        format!(
            "This was found by {who}, not by the AI. The AI only explains findings; \
             it does not detect them."
        )
    }
}

impl Explanation {
    /// The three parts in order, each labelled. Behaviour 1.
    pub fn render(&self) -> Vec<String> {
        let mut out = vec![
            format!("What happened: {}", self.what),
            format!("Why it matters: {}", self.why),
            format!("What to do: {}", self.todo),
            String::new(),
            self.detector.attribution(),
        ];
        if !self.missing_evidence.is_empty() {
            // Behaviour 3: SAY it, rather than producing an explanation that
            // reads as complete.
            out.push(String::new());
            out.push(format!(
                "Some evidence is no longer stored ({}), so this explanation is \
                 based on what is left.",
                self.missing_evidence.join(", ")
            ));
        }
        out
    }

    pub fn is_complete(&self) -> bool {
        self.missing_evidence.is_empty()
    }
}

/// What `explain` needs to fetch. Named so a test can assert the right read
/// tools were consulted rather than that an answer merely came back.
pub const EVIDENCE_TOOLS: [&str; 3] = ["events.query", "process.lineage", "destinations.get"];

/// Behaviour 3: which pieces of evidence the target names but the store no
/// longer has.
pub fn missing_evidence(target: &Value, available_event_ids: &[String]) -> Vec<String> {
    let mut missing = Vec::new();
    if let Some(ids) = target["evidence"]["event_ids"].as_array() {
        for id in ids {
            let Some(id) = id.as_str() else { continue };
            if !available_event_ids.iter().any(|a| a == id) {
                missing.push(id.to_string());
            }
        }
    }
    missing
}

/// Behaviour 4: one explanation per target, for the session.
///
/// Keyed on the target id AND the detector version: a model that has been
/// retrained is a different detector, and serving the old explanation for its
/// finding would attribute it to a version that never ran.
#[derive(Default)]
pub struct SessionCache {
    entries: HashMap<String, Explanation>,
    hits: u64,
    misses: u64,
}

impl SessionCache {
    fn key(target_id: &str, d: &Detector) -> String {
        format!("{target_id}\u{1}{}\u{1}{}", d.id, d.version)
    }

    pub fn get(&mut self, target_id: &str, d: &Detector) -> Option<&Explanation> {
        let k = Self::key(target_id, d);
        if self.entries.contains_key(&k) {
            self.hits += 1;
            self.entries.get(&k)
        } else {
            self.misses += 1;
            None
        }
    }

    pub fn put(&mut self, target_id: &str, e: Explanation) {
        let k = Self::key(target_id, &e.detector);
        self.entries.insert(k, e);
    }

    pub fn hits(&self) -> u64 {
        self.hits
    }

    pub fn misses(&self) -> u64 {
        self.misses
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The cache is per SESSION, so it is dropped rather than persisted: an
    /// explanation written against yesterday's evidence would be served after
    /// retention had deleted the evidence it cites.
    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

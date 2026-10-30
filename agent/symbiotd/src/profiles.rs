//! Execution profiles — `03-agent/04-action-executor/execution-profiles`.
//!
//! A profile maps every action category to `auto`, `confirm` or `denied`.
//! It is the operator's standing answer to "may Symbiot do this kind of
//! thing without asking me", and it is checked on the AGENT, so a compromised
//! App cannot widen it.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

use crate::registry::ACTION_CATEGORIES;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Gate {
    /// Runs without asking.
    Auto,
    /// Waits for a human.
    Confirm,
    /// Never runs.
    Denied,
}

impl Gate {
    pub fn as_str(self) -> &'static str {
        match self {
            Gate::Auto => "auto",
            Gate::Confirm => "confirm",
            Gate::Denied => "denied",
        }
    }

    pub fn parse(s: &str) -> Option<Gate> {
        Some(match s {
            "auto" => Gate::Auto,
            "confirm" => Gate::Confirm,
            "denied" => Gate::Denied,
            _ => return None,
        })
    }

    /// The STRICTEST of two gates. `Ord` is derived in the right order
    /// (Auto < Confirm < Denied) so this is a max, and that ordering is
    /// load-bearing: every gate decision in the executor is a max over
    /// several sources, and a wrong order would silently loosen one.
    pub fn strictest(self, other: Gate) -> Gate {
        self.max(other)
    }
}

/// `action-schema.md` §5's three built-ins. They cannot be edited or deleted
/// (behaviour 1): a profile the operator thinks they know the meaning of
/// must keep that meaning.
pub const BUILTIN_NAMES: [&str; 3] = ["read-only", "routine-maintenance", "full-control"];

/// Behaviour 2.
pub const DEFAULT_PROFILE: &str = "routine-maintenance";

/// The categories whose tools can ever be non-destructive, and so are the
/// only ones a custom profile may set to `auto` (behaviour 3).
///
/// `read` is always auto. Everything else here WRITES but is reversible and
/// bounded; the excluded ones either cannot be undone or change what Symbiot
/// itself is allowed to see.
const AUTO_ALLOWED: [&str; 4] = ["read", "network_block", "network_unblock", "config_change"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub builtin: bool,
    /// Category -> gate. Every §3 category is present, so a lookup can never
    /// silently miss and fall back to something permissive.
    pub gates: BTreeMap<String, Gate>,
}

impl Profile {
    /// `action-schema.md` §5, verbatim.
    pub fn builtin(name: &str) -> Option<Profile> {
        let g = |cat: &str| -> Gate {
            match (name, cat) {
                (_, "read") => Gate::Auto,
                ("read-only", _) => Gate::Denied,
                // routine-maintenance denies the three that change what the
                // machine lets in or who it belongs to.
                ("routine-maintenance", "firewall_change" | "user_change" | "capture_change") => {
                    Gate::Denied
                }
                ("routine-maintenance", _) => Gate::Confirm,
                ("full-control", _) => Gate::Confirm,
                _ => Gate::Denied,
            }
        };
        if !BUILTIN_NAMES.contains(&name) {
            return None;
        }
        Some(Profile {
            name: name.to_string(),
            builtin: true,
            gates: ACTION_CATEGORIES
                .iter()
                .map(|c| (c.to_string(), g(c)))
                .collect(),
        })
    }

    pub fn gate_for(&self, category: &str) -> Gate {
        // A category the profile does not know is DENIED, not auto. A new
        // category added to the contract must be mapped deliberately; the
        // alternative is that adding one quietly permits it everywhere.
        self.gates.get(category).copied().unwrap_or(Gate::Denied)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfileError {
    /// Behaviour 1.
    BuiltinImmutable(String),
    /// Behaviour 3: `auto` on a category that can hold a destructive tool.
    AutoNotAllowed(String),
    UnknownCategory(String),
    UnknownProfile(String),
    /// Behaviour 6.
    DeniedByActor(String),
}

impl std::fmt::Display for ProfileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProfileError::BuiltinImmutable(n) => write!(
                f,
                "\"{n}\" is a built-in profile and cannot be changed; copy it under a new name"
            ),
            ProfileError::AutoNotAllowed(c) => write!(
                f,
                "\"{c}\" cannot be set to auto: it can hold destructive tools, \
                 and those always ask (P2)"
            ),
            ProfileError::UnknownCategory(c) => write!(f, "\"{c}\" is not an action category"),
            ProfileError::UnknownProfile(n) => write!(f, "no profile \"{n}\""),
            ProfileError::DeniedByActor(a) => {
                write!(f, "DENIED_BY_ACTOR: \"{a}\" may not change execution profiles")
            }
        }
    }
}

impl ProfileError {
    pub fn code(&self) -> &'static str {
        match self {
            ProfileError::DeniedByActor(_) => "DENIED_BY_ACTOR",
            _ => "INVALID_ARGS",
        }
    }
}

#[derive(Clone)]
pub struct ProfileSet {
    profiles: BTreeMap<String, Profile>,
    active: String,
}

impl Default for ProfileSet {
    fn default() -> Self {
        let mut profiles = BTreeMap::new();
        for n in BUILTIN_NAMES {
            profiles.insert(n.to_string(), Profile::builtin(n).expect("built-in"));
        }
        Self { profiles, active: DEFAULT_PROFILE.to_string() }
    }
}

impl ProfileSet {
    pub fn active(&self) -> &Profile {
        self.profiles
            .get(&self.active)
            .expect("the active profile always exists")
    }

    pub fn active_name(&self) -> &str {
        &self.active
    }

    pub fn get(&self, name: &str) -> Option<&Profile> {
        self.profiles.get(name)
    }

    pub fn names(&self) -> Vec<&str> {
        self.profiles.keys().map(String::as_str).collect()
    }

    /// Behaviour 6: AI actors may not change profiles, which is also
    /// `operator-permissions.md` §2 — no profile can allow it.
    fn human_only(actor: &str) -> Result<(), ProfileError> {
        // The TYPE, before the colon: an actor is `human` or `human:ek`, and
        // matching the whole string refused every identified human.
        let kind = actor.split(':').next().unwrap_or(actor);
        if matches!(kind, "human" | "remote_human") {
            Ok(())
        } else {
            Err(ProfileError::DeniedByActor(actor.to_string()))
        }
    }

    /// Behaviour 3: clone a built-in and edit it.
    pub fn save(
        &mut self,
        name: &str,
        from: &str,
        overrides: &[(String, Gate)],
        actor: &str,
    ) -> Result<(), ProfileError> {
        Self::human_only(actor)?;
        if BUILTIN_NAMES.contains(&name) {
            return Err(ProfileError::BuiltinImmutable(name.to_string()));
        }
        let base = self
            .profiles
            .get(from)
            .ok_or_else(|| ProfileError::UnknownProfile(from.to_string()))?
            .clone();
        let mut gates = base.gates;
        for (cat, gate) in overrides {
            if !ACTION_CATEGORIES.contains(&cat.as_str()) {
                return Err(ProfileError::UnknownCategory(cat.clone()));
            }
            // Behaviour 3's refusal, naming the category — "invalid profile"
            // leaves the operator guessing which line they got wrong.
            if *gate == Gate::Auto && !AUTO_ALLOWED.contains(&cat.as_str()) {
                return Err(ProfileError::AutoNotAllowed(cat.clone()));
            }
            gates.insert(cat.clone(), *gate);
        }
        self.profiles.insert(
            name.to_string(),
            Profile { name: name.to_string(), builtin: false, gates },
        );
        Ok(())
    }

    pub fn delete(&mut self, name: &str, actor: &str) -> Result<(), ProfileError> {
        Self::human_only(actor)?;
        if BUILTIN_NAMES.contains(&name) {
            return Err(ProfileError::BuiltinImmutable(name.to_string()));
        }
        self.profiles
            .remove(name)
            .map(|_| ())
            .ok_or_else(|| ProfileError::UnknownProfile(name.to_string()))
    }

    pub fn set_active(&mut self, name: &str, actor: &str) -> Result<(), ProfileError> {
        Self::human_only(actor)?;
        if !self.profiles.contains_key(name) {
            return Err(ProfileError::UnknownProfile(name.to_string()));
        }
        self.active = name.to_string();
        Ok(())
    }

    /// Behaviour 5.
    pub fn status_field(&self) -> Value {
        json!(self.active)
    }
}

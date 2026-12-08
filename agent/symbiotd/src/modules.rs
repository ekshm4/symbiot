//! Module loader — `03-agent/01-runtime/module-loader`.
//!
//! Modules are the parts of the Agent that can be switched off: capture
//! sources, response modules, compliance checks. The loader's job is almost
//! entirely isolation — one module failing, panicking or flooding must not
//! take anything else with it, because the whole point of a security agent is
//! that it keeps working when something goes wrong.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, VecDeque};

/// Behaviour 5's per-module channel bound.
pub const CHANNEL_CAPACITY: usize = 1_024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Health {
    /// Never initialized, because config disabled it.
    Disabled,
    Starting,
    Running,
    Stopped,
    /// Behaviours 1, 2 and 8.
    Failed,
}

impl Health {
    pub fn as_str(self) -> &'static str {
        match self {
            Health::Disabled => "disabled",
            Health::Starting => "starting",
            Health::Running => "running",
            Health::Stopped => "stopped",
            Health::Failed => "failed",
        }
    }

    pub fn is_running(self) -> bool {
        self == Health::Running
    }
}

/// What a module declares about itself.
#[derive(Debug, Clone)]
pub struct ModuleSpec {
    pub id: String,
    pub name: String,
    pub version: String,
    /// Tool names this module serves.
    pub tools: Vec<String>,
    /// Behaviour 5: which events it wants, as `category/type` with `*`
    /// allowed on either side.
    pub subscribes: Vec<String>,
    pub enabled_by_default: bool,
}

/// How a module's `init`/`start` went. A module reports its own failure
/// rather than the loader guessing, so the reason reaches `system.modules`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartOutcome {
    Ok,
    /// Behaviour 1: init or start failed, with the reason.
    Failed(String),
    /// Behaviour 2: it panicked.
    Panicked(String),
}

#[derive(Debug, Clone)]
pub struct Module {
    pub spec: ModuleSpec,
    pub health: Health,
    pub error: Option<String>,
    /// Behaviour 5's bounded queue.
    queue: VecDeque<Value>,
    /// Behaviour 5 and 9: events dropped because the queue was full.
    pub dropped: u64,
    /// Behaviour 3: proof that a disabled module holds nothing.
    pub tasks: usize,
}

impl Module {
    pub fn queue_len(&self) -> usize {
        self.queue.len()
    }

    pub fn take_events(&mut self) -> Vec<Value> {
        self.queue.drain(..).collect()
    }
}

/// Behaviour 5's filter. `category/type`, with `*` on either side.
///
/// A filter nobody can read is a filter nobody will get right, so the syntax
/// is two segments and a wildcard, not a query language.
pub fn matches(filter: &str, category: &str, etype: &str) -> bool {
    let (fc, ft) = filter.split_once('/').unwrap_or((filter, "*"));
    (fc == "*" || fc == category) && (ft == "*" || ft == etype)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InvokeError {
    /// Behaviour 7.
    ModuleDisabled(String),
    ModuleFailed { module: String, why: String },
    NotFound(String),
}

impl InvokeError {
    pub fn code(&self) -> &'static str {
        match self {
            InvokeError::ModuleDisabled(_) => "MODULE_DISABLED",
            InvokeError::ModuleFailed { .. } => "MODULE_FAILED",
            InvokeError::NotFound(_) => "NOT_FOUND",
        }
    }
}

impl std::fmt::Display for InvokeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InvokeError::ModuleDisabled(m) => write!(
                f,
                "MODULE_DISABLED: the {m} module is switched off; turn it on to use this tool"
            ),
            InvokeError::ModuleFailed { module, why } => write!(
                f,
                "MODULE_FAILED: the {module} module did not start ({why}), so its tools \
                 are unavailable"
            ),
            InvokeError::NotFound(t) => write!(f, "NOT_FOUND: no tool {t}"),
        }
    }
}

#[derive(Default)]
pub struct ModuleRegistry {
    /// Registry ORDER matters for behaviour 1 and 8: initialization is in
    /// order, and the SECOND module to claim a tool name is the one that
    /// fails. A map would make "second" arbitrary.
    order: Vec<String>,
    modules: BTreeMap<String, Module>,
    /// tool name -> module id, for behaviours 6, 7 and 8.
    tools: BTreeMap<String, String>,
}

impl ModuleRegistry {
    pub fn len(&self) -> usize {
        self.modules.len()
    }

    pub fn is_empty(&self) -> bool {
        self.modules.is_empty()
    }

    pub fn get(&self, id: &str) -> Option<&Module> {
        self.modules.get(id)
    }

    /// Mutable, so a consumer can drain one module's queue. Draining is the
    /// other half of behaviour 5: the bound only means anything if one
    /// module keeping up is unaffected by another falling behind.
    pub fn get_mut(&mut self, id: &str) -> Option<&mut Module> {
        self.modules.get_mut(id)
    }

    /// Which module has CLAIMED a tool name, running or not.
    ///
    /// Exposed because the claim is what behaviour 8 is about and it was
    /// otherwise unobservable: `resolve` answers from each module's health,
    /// so two different claim behaviours were indistinguishable from outside
    /// and a mutation run found both untested.
    pub fn tool_owner(&self, tool: &str) -> Option<&str> {
        self.tools.get(tool).map(String::as_str)
    }

    pub fn ids(&self) -> Vec<&str> {
        self.order.iter().map(String::as_str).collect()
    }

    /// Register and initialize, in order.
    ///
    /// `start` is injected so a failure and a panic can both be exercised
    /// without a module that really panics — catching a panic for real needs
    /// `catch_unwind` around a task, and what is worth testing is what the
    /// loader DOES about it.
    pub fn load(
        &mut self,
        specs: Vec<ModuleSpec>,
        config_enabled: &dyn Fn(&str) -> Option<bool>,
        start: &mut dyn FnMut(&ModuleSpec) -> StartOutcome,
    ) -> Vec<Value> {
        let mut errors = Vec::new();
        for spec in specs {
            let id = spec.id.clone();
            let enabled = config_enabled(&id).unwrap_or(spec.enabled_by_default);

            // Behaviour 3: never initialized, so `start` is not even called.
            // A module that is off must cost nothing — not a task, not a
            // probe, not a file handle.
            if !enabled {
                self.order.push(id.clone());
                self.modules.insert(
                    id,
                    Module {
                        spec,
                        health: Health::Disabled,
                        error: None,
                        queue: VecDeque::new(),
                        dropped: 0,
                        tasks: 0,
                    },
                );
                continue;
            }

            // Behaviour 8: the SECOND module to claim a tool name fails with
            // CONFLICT. Two modules serving one name would make which one
            // answers depend on iteration order.
            let clash = spec
                .tools
                .iter()
                .find(|t| self.tools.contains_key(*t))
                .cloned();
            if let Some(t) = clash {
                let owner = self.tools.get(&t).cloned().unwrap_or_default();
                let why = format!("CONFLICT: tool {t} is already served by {owner}");
                errors.push(error_event(&id, &why));
                self.order.push(id.clone());
                self.modules.insert(
                    id,
                    Module {
                        spec,
                        health: Health::Failed,
                        error: Some(why),
                        queue: VecDeque::new(),
                        dropped: 0,
                        tasks: 0,
                    },
                );
                continue;
            }

            let outcome = start(&spec);
            let (health, error, tasks) = match &outcome {
                StartOutcome::Ok => (Health::Running, None, 1),
                // Behaviours 1 and 2: marked Failed with the reason, tasks
                // cancelled, and the Agent CONTINUES.
                StartOutcome::Failed(e) => (Health::Failed, Some(e.clone()), 0),
                StartOutcome::Panicked(e) => {
                    (Health::Failed, Some(format!("panicked: {e}")), 0)
                }
            };
            if health == Health::Failed {
                errors.push(error_event(&id, error.as_deref().unwrap_or("failed")));
            } else {
                for t in &spec.tools {
                    self.tools.insert(t.clone(), id.clone());
                }
            }
            self.order.push(id.clone());
            self.modules.insert(
                id,
                Module { spec, health, error, queue: VecDeque::new(), dropped: 0, tasks },
            );
        }
        errors
    }

    /// Behaviour 4: stop or start at runtime, without restarting the Agent.
    pub fn set_enabled(
        &mut self,
        id: &str,
        enabled: bool,
        start: &mut dyn FnMut(&ModuleSpec) -> StartOutcome,
    ) -> Result<Health, InvokeError> {
        let m = self
            .modules
            .get_mut(id)
            .ok_or_else(|| InvokeError::NotFound(id.to_string()))?;
        if !enabled {
            m.health = Health::Stopped;
            m.tasks = 0;
            // A stopped module's queued events go: holding them would mean a
            // flood of stale events the moment it comes back.
            m.queue.clear();
            // Its tool CLAIM stays. The claim is about registration, not
            // about running: freeing it would let another module take the
            // name while this one is off, and then the restart would fail
            // with CONFLICT on its own tool. `resolve` reports
            // MODULE_DISABLED from the module's health, so nothing is served
            // meanwhile.
            return Ok(Health::Stopped);
        }
        let spec = m.spec.clone();
        let outcome = start(&spec);
        let m = self.modules.get_mut(id).expect("just borrowed");
        match outcome {
            StartOutcome::Ok => {
                m.health = Health::Running;
                m.error = None;
                m.tasks = 1;
                for t in spec.tools {
                    self.tools.insert(t, id.to_string());
                }
                Ok(Health::Running)
            }
            StartOutcome::Failed(e) | StartOutcome::Panicked(e) => {
                m.health = Health::Failed;
                m.error = Some(e);
                m.tasks = 0;
                Ok(Health::Failed)
            }
        }
    }

    /// Behaviour 5: deliver to every RUNNING module whose filter matches, and
    /// never let one module's backlog block another.
    ///
    /// Returns the ids that took it. Delivery is per-module and bounded, so a
    /// module that stops draining loses its own oldest events and nobody
    /// else's.
    pub fn deliver(&mut self, event: &Value) -> Vec<String> {
        let category = event["event"]["category"].as_str().unwrap_or("");
        let etype = event["event"]["type"].as_str().unwrap_or("");
        let mut took = Vec::new();
        for id in &self.order {
            let Some(m) = self.modules.get_mut(id) else { continue };
            if !m.health.is_running() {
                continue;
            }
            if !m.spec.subscribes.iter().any(|f| matches(f, category, etype)) {
                continue;
            }
            if m.queue.len() >= CHANNEL_CAPACITY {
                // Drop-oldest with a counter. Dropping the NEWEST would make
                // a stuck module permanently blind to the present, which is
                // the worse failure for a security module.
                m.queue.pop_front();
                m.dropped += 1;
            }
            m.queue.push_back(event.clone());
            took.push(id.clone());
        }
        took
    }

    /// Behaviour 6: core tools plus running modules' tools, filtered.
    /// A stopped module's tools are OMITTED rather than listed as broken: a
    /// tool a client can see is a tool it will try.
    pub fn list_tools<'a>(&self, core: &'a [Value], actor: Option<&str>, remote: bool) -> Vec<Value> {
        let mut out: Vec<Value> = Vec::new();
        for d in core {
            if Self::visible(d, actor, remote) {
                out.push(d.clone());
            }
        }
        for id in &self.order {
            let Some(m) = self.modules.get(id) else { continue };
            if !m.health.is_running() {
                continue;
            }
            for t in &m.spec.tools {
                out.push(json!({"name": t, "module": id, "effect": "read",
                                "actors": ["human", "copilot", "operator"],
                                "remote": false}));
            }
        }
        out.retain(|d| Self::visible(d, actor, remote));
        out.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
        out
    }

    fn visible(d: &Value, actor: Option<&str>, remote: bool) -> bool {
        if remote && d["remote"].as_bool() != Some(true) {
            return false;
        }
        match actor {
            None => true,
            Some(a) => d["actors"]
                .as_array()
                .is_some_and(|l| l.iter().any(|x| x.as_str() == Some(a))),
        }
    }

    /// Behaviour 7: a tool of a disabled or failed module is refused with the
    /// reason, which are DIFFERENT problems — one the user can fix by turning
    /// it on, the other they cannot.
    pub fn resolve(&self, tool: &str) -> Result<&Module, InvokeError> {
        // The CLAIM first: if a module holds this name, it is the one that
        // answers. Without this, a module that failed on a name-conflict was
        // found before the module that actually owns the name, and a working
        // tool reported MODULE_FAILED on behalf of a module that never
        // loaded.
        if let Some(owner) = self.tools.get(tool) {
            if let Some(m) = self.modules.get(owner) {
                return match m.health {
                    Health::Running => Ok(m),
                    Health::Failed => Err(InvokeError::ModuleFailed {
                        module: owner.clone(),
                        why: m.error.clone().unwrap_or_else(|| "unknown".into()),
                    }),
                    _ => Err(InvokeError::ModuleDisabled(owner.clone())),
                };
            }
        }
        // No claim: a module may still DECLARE it and have failed or been
        // switched off, which is MODULE_FAILED / MODULE_DISABLED rather than
        // NOT_FOUND — the tool exists, it is just unavailable.
        for id in &self.order {
            let Some(m) = self.modules.get(id) else { continue };
            if !m.spec.tools.iter().any(|t| t == tool) {
                continue;
            }
            return match m.health {
                Health::Running => Ok(m),
                Health::Failed => Err(InvokeError::ModuleFailed {
                    module: id.clone(),
                    why: m.error.clone().unwrap_or_else(|| "unknown".into()),
                }),
                _ => Err(InvokeError::ModuleDisabled(id.clone())),
            };
        }
        Err(InvokeError::NotFound(tool.to_string()))
    }

    /// Behaviour 9: `system.modules`.
    pub fn status(&self) -> Vec<Value> {
        self.order
            .iter()
            .filter_map(|id| self.modules.get(id))
            .map(|m| {
                json!({
                    "id": m.spec.id,
                    "name": m.spec.name,
                    "version": m.spec.version,
                    "enabled": m.health != Health::Disabled,
                    "health": m.health.as_str(),
                    "dropped_events": m.dropped,
                    // The reason is here too: a module reported `failed` with
                    // no reason is a support question nobody can answer.
                    "error": m.error,
                })
            })
            .collect()
    }
}

/// Behaviour 2's `agent/error`.
pub fn error_event(module: &str, why: &str) -> Value {
    json!({
        "event": {"kind": "event", "category": "agent", "type": "error",
                  "action": "module_failed", "outcome": "failure",
                  "module": "runtime.modules"},
        "error": {"module": module, "message": why},
        "symbiot": {"tags": ["module_failed"]},
    })
}

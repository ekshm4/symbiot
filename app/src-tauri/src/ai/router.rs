//! Model router — `02-backend/02-ai-engine/model-router`.
//!
//! Which model does which job. The routing itself is small; what matters is
//! the refusals, because every one of them is a P1 boundary: a role with no
//! allowed model must report unavailable rather than quietly falling back to
//! a cloud model the user never permitted.

use serde::{Deserialize, Serialize};

use super::guard::Locality;
use super::provider::ModelInfo;

/// The contract's seven roles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Explain,
    Copilot,
    Operator,
    Coding,
    Summarize,
    LabelSuggest,
    PlanReview,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Role::Explain => "explain",
            Role::Copilot => "copilot",
            Role::Operator => "operator",
            Role::Coding => "coding",
            Role::Summarize => "summarize",
            Role::LabelSuggest => "label_suggest",
            Role::PlanReview => "plan_review",
        }
    }

    pub fn parse(s: &str) -> Option<Role> {
        Some(match s {
            "explain" => Role::Explain,
            "copilot" => Role::Copilot,
            "operator" => Role::Operator,
            "coding" => Role::Coding,
            "summarize" => Role::Summarize,
            "label_suggest" => Role::LabelSuggest,
            "plan_review" => Role::PlanReview,
            _ => return None,
        })
    }
}

pub const ALL_ROLES: [Role; 7] = [
    Role::Explain,
    Role::Copilot,
    Role::Operator,
    Role::Coding,
    Role::Summarize,
    Role::LabelSuggest,
    Role::PlanReview,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Single,
    Fallback,
    ParallelCompare,
    PlanReview,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelRef {
    pub provider_id: String,
    pub model: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RouteConfig {
    pub role: Role,
    pub mode: Mode,
    /// Order matters for `fallback`.
    pub models: Vec<ModelRef>,
    /// Behaviour 3: false for every role until the user turns it on and reads
    /// the explanation.
    pub allow_cloud: bool,
}

impl RouteConfig {
    /// Behaviour 3's default. Written as a constructor rather than a Default
    /// impl so no code path can get a route with `allow_cloud: true` by
    /// forgetting to set it.
    pub fn new(role: Role, models: Vec<ModelRef>) -> Self {
        Self { role, mode: Mode::Single, models, allow_cloud: false }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unavailable {
    /// No model is configured at all.
    NoModels,
    /// Models exist, but every one is cloud and this role does not allow it.
    CloudNotAllowed,
    /// The named model is not in the catalogue (a stale route in app.toml).
    ModelMissing(String),
}

pub struct Router {
    catalogue: Vec<ModelInfo>,
    routes: Vec<RouteConfig>,
}

impl Router {
    pub fn new(catalogue: Vec<ModelInfo>, routes: Vec<RouteConfig>) -> Self {
        Self { catalogue, routes }
    }

    /// Behaviour 1: with exactly one model configured, every role routes to
    /// it — subject to each role's own `allow_cloud`.
    ///
    /// The single-model case is the common one (someone running Ollama), and
    /// making them write seven routes to use it would be the kind of setup
    /// friction that stops the feature being used at all.
    pub fn implicit_routes(catalogue: &[ModelInfo]) -> Vec<RouteConfig> {
        if catalogue.len() != 1 {
            return Vec::new();
        }
        let m = &catalogue[0];
        ALL_ROLES
            .iter()
            .map(|r| {
                RouteConfig::new(
                    *r,
                    vec![ModelRef { provider_id: m.provider_id.clone(), model: m.model.clone() }],
                )
            })
            .collect()
    }

    fn route_for(&self, role: Role) -> Option<&RouteConfig> {
        self.routes.iter().find(|r| r.role == role)
    }

    fn info(&self, m: &ModelRef) -> Option<&ModelInfo> {
        self.catalogue
            .iter()
            .find(|c| c.provider_id == m.provider_id && c.model == m.model)
    }

    /// The models this role may actually use, in order.
    pub fn resolve(&self, role: Role) -> Result<Vec<&ModelInfo>, Unavailable> {
        let Some(route) = self.route_for(role) else {
            // No explicit route: fall back to the implicit single-model rule.
            if self.catalogue.len() == 1 {
                let m = &self.catalogue[0];
                return if m.locality == Locality::Cloud {
                    // No route means no allow_cloud, and the default is false.
                    Err(Unavailable::CloudNotAllowed)
                } else {
                    Ok(vec![m])
                };
            }
            return Err(Unavailable::NoModels);
        };
        if route.models.is_empty() {
            return Err(Unavailable::NoModels);
        }
        let mut out = Vec::new();
        let mut blocked_by_cloud = false;
        for r in &route.models {
            let Some(info) = self.info(r) else {
                // A stale route naming a model that is gone is reported as
                // such: silently skipping it would make a typo look like a
                // working route with one fewer model.
                return Err(Unavailable::ModelMissing(format!("{}/{}", r.provider_id, r.model)));
            };
            if info.locality == Locality::Cloud && !route.allow_cloud {
                blocked_by_cloud = true;
                continue;
            }
            out.push(info);
        }
        if out.is_empty() {
            return Err(if blocked_by_cloud {
                Unavailable::CloudNotAllowed
            } else {
                Unavailable::NoModels
            });
        }
        Ok(out)
    }

    /// Behaviour 2: `AiService.available(role)`.
    pub fn available(&self, role: Role) -> bool {
        self.resolve(role).is_ok()
    }

    /// The locality each role would actually use, for `guard::local_badge`.
    /// A role that is unavailable contributes nothing rather than counting as
    /// local, which would turn an unconfigured Agent green for the wrong
    /// reason.
    pub fn role_localities(&self) -> Vec<Locality> {
        ALL_ROLES
            .iter()
            .filter_map(|r| self.resolve(*r).ok())
            .filter_map(|ms| ms.first().map(|m| m.locality))
            .collect()
    }

    pub fn mode(&self, role: Role) -> Mode {
        self.route_for(role).map(|r| r.mode).unwrap_or(Mode::Single)
    }
}

/// Behaviour 3: enabling `allow_cloud` shows a one-time explanation of what
/// would leave. The text is built here, beside the rule, so it cannot say
/// something the code does not do.
pub fn cloud_explanation(role: Role, model: &ModelInfo, mask_hosts: bool) -> String {
    let mut s = format!(
        "Turning on cloud for {} sends that role's prompts to {} ({}). \
         Secrets are removed first: keys, tokens, passwords and your own patterns.",
        role.as_str(),
        model.display,
        model.provider_id,
    );
    if mask_hosts {
        s.push_str(" Hostnames, usernames and private addresses are replaced too.");
    } else {
        s.push_str(
            " Hostnames, usernames and private addresses are NOT replaced \
             unless you turn on host masking.",
        );
    }
    s.push_str(" Everything else keeps working locally with cloud off.");
    s
}

/// Behaviour 4: `[[ai.routes]]` in `app.toml`.
///
/// Written and read here rather than by a generic serializer so the
/// `allow_cloud` default survives a file that omits it — a missing key must
/// mean false, never "whatever the struct had".
pub fn routes_to_toml(routes: &[RouteConfig]) -> String {
    let mut s = String::new();
    for r in routes {
        s.push_str("[[ai.routes]]\n");
        s.push_str(&format!("role = \"{}\"\n", r.role.as_str()));
        s.push_str(&format!(
            "mode = \"{}\"\n",
            match r.mode {
                Mode::Single => "single",
                Mode::Fallback => "fallback",
                Mode::ParallelCompare => "parallel_compare",
                Mode::PlanReview => "plan_review",
            }
        ));
        s.push_str(&format!("allow_cloud = {}\n", r.allow_cloud));
        for m in &r.models {
            s.push_str(&format!(
                "models = [{{ provider_id = \"{}\", model = \"{}\" }}]\n",
                m.provider_id, m.model
            ));
        }
        s.push('\n');
    }
    s
}

/// Parse `[[ai.routes]]` back. A malformed entry is SKIPPED with its reason
/// rather than defaulting to something permissive.
pub fn routes_from_toml(text: &str) -> (Vec<RouteConfig>, Vec<String>) {
    let mut out = Vec::new();
    let mut problems = Vec::new();
    for block in text.split("[[ai.routes]]").skip(1) {
        let mut role = None;
        let mut mode = Mode::Single;
        let mut allow_cloud = false;
        let mut models = Vec::new();
        for line in block.lines() {
            let line = line.trim();
            let Some((k, v)) = line.split_once('=') else { continue };
            let k = k.trim();
            let v = v.trim();
            match k {
                "role" => role = Role::parse(v.trim_matches('"')),
                "mode" => {
                    mode = match v.trim_matches('"') {
                        "fallback" => Mode::Fallback,
                        "parallel_compare" => Mode::ParallelCompare,
                        "plan_review" => Mode::PlanReview,
                        _ => Mode::Single,
                    }
                }
                // Anything that is not exactly `true` is false. A typo must
                // not enable cloud.
                "allow_cloud" => allow_cloud = v == "true",
                "models" => {
                    let pid = between(v, "provider_id = \"", "\"");
                    let model = between(v, "model = \"", "\"");
                    if let (Some(p), Some(m)) = (pid, model) {
                        models.push(ModelRef { provider_id: p, model: m });
                    }
                }
                _ => {}
            }
        }
        match role {
            Some(r) => out.push(RouteConfig { role: r, mode, models, allow_cloud }),
            None => problems.push("a route with no recognised role was ignored".into()),
        }
    }
    (out, problems)
}

fn between(s: &str, open: &str, close: &str) -> Option<String> {
    let start = s.find(open)? + open.len();
    let rest = &s[start..];
    let end = rest.find(close)?;
    Some(rest[..end].to_string())
}

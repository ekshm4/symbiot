//! `AiService` — the one way a model is reached.
//!
//! The engine beside this file has been complete and unreachable: a router, a
//! runtime that turns a model's write intentions into a plan, an injection
//! defence, a privacy guard, versioned prompts, 42 tests — and no
//! `#[tauri::command]` anywhere, while the live path was a `fetch` in
//! `settings/connection.ts` with its system prompt written inline.
//!
//! Two paths to a model means two sets of rules, and the one that was live had
//! none of these: no role, no prompt file, no `<data untrusted>` wrapper, no
//! redaction class counts. This is the seam that makes the engine the path,
//! so P5 and P6 are applied once rather than remembered twice.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::guard::{self, GuardConfig, Locality};
use super::injection;
use super::provider::{self, ProviderConfig, ProviderKind};
use super::router::Role;
use super::runtime;

/// What the webview sends: the endpoint it already holds, plus the ask.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AskRequest {
    /// `explain | copilot | operator | coding | summarize | …`
    pub role: String,
    /// The person's own words. Never wrapped as data — this is instruction.
    pub prompt: String,
    /// Captured data the answer should be about, each a separate block.
    #[serde(default)]
    pub context: Vec<ContextBlock>,
    /// Earlier turns, oldest first.
    #[serde(default)]
    pub history: Vec<Turn>,
    pub endpoint: Endpoint,
    #[serde(default = "default_timeout")]
    pub timeout: u64,
}

fn default_timeout() -> u64 {
    60
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContextBlock {
    /// Where it came from — "terminal output", "alert", "process tree".
    pub source: String,
    pub text: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Turn {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Endpoint {
    pub id: String,
    /// `ollama | openai | anthropic`, as the settings panel spells them.
    pub kind: String,
    pub base_url: String,
    pub model: String,
    #[serde(default)]
    pub api_key: Option<String>,
    /// Behaviour 2 of the privacy guard: a LAN server may be MARKED cloud.
    /// The reverse is refused, in `provider::locality_of`.
    #[serde(default)]
    pub marked_cloud: bool,
}

/// What the screen gets back, with the facts it must display.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AskAnswer {
    pub text: String,
    /// `local` or `cloud` — what the badge shows, decided here and not by the
    /// caller.
    pub locality: String,
    pub model: String,
    /// Which prompt file produced this, so an answer can be traced to its text.
    pub prompt_version: u32,
    /// How many values the guard masked before the prompt left the machine.
    pub redactions: u32,
    /// Behaviour 2 of the injection defence: context that reads like
    /// instructions. A warning on top of the structural defence, never
    /// instead of it.
    pub flagged: Vec<String>,
}

fn kind_of(s: &str) -> Result<ProviderKind, String> {
    Ok(match s {
        "ollama" | "openai" => ProviderKind::OpenaiCompatible,
        "anthropic" => ProviderKind::Anthropic,
        "google" => ProviderKind::Google,
        other => return Err(format!("unknown endpoint kind \"{other}\"")),
    })
}

/// The body each provider expects. Ollama and OpenAI share a shape; Anthropic
/// takes the system prompt out of the messages.
fn chat_body(ep: &Endpoint, system: &str, messages: Vec<Value>) -> Value {
    if ep.kind == "anthropic" {
        json!({
            "model": ep.model, "system": system, "messages": messages,
            "max_tokens": 2048, "stream": false,
        })
    } else {
        let mut all = vec![json!({"role": "system", "content": system})];
        all.extend(messages);
        json!({"model": ep.model, "messages": all, "stream": false})
    }
}

fn answer_text(kind: &str, v: &Value) -> String {
    let pick = |x: &Value| x.as_str().unwrap_or("").trim().to_string();
    match kind {
        "ollama" => pick(&v["message"]["content"]),
        "anthropic" => v["content"]
            .as_array()
            .map(|parts| {
                parts
                    .iter()
                    .filter(|p| p["type"] == "text")
                    .map(|p| pick(&p["text"]))
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .unwrap_or_default(),
        _ => pick(&v["choices"][0]["message"]["content"]),
    }
}

/// Ask a model, through the engine.
///
/// The order is the point: the role picks a versioned prompt file, captured
/// data is wrapped as data, the whole thing is guarded for the endpoint's
/// locality, and only then does anything leave.
#[tauri::command]
pub async fn ai_ask(request: AskRequest) -> Result<AskAnswer, String> {
    let role = Role::parse(&request.role)
        .ok_or_else(|| format!("unknown AI role \"{}\"", request.role))?;
    if request.prompt.trim().is_empty() {
        return Err("Ask a question first.".into());
    }

    let cfg = ProviderConfig {
        id: request.endpoint.id.clone(),
        kind: kind_of(&request.endpoint.kind)?,
        base_url: request.endpoint.base_url.clone(),
        api_key_ref: None,
        marked_cloud: request.endpoint.marked_cloud,
    };
    let locality = provider::locality_of(&cfg);

    // Behaviour 7: a versioned file, never an inline string.
    let prompt = runtime::load_prompt(&runtime::prompt_dir(), role)?;
    let system = runtime::full_system_prompt(&prompt);

    // P5. The person's words are instruction; everything captured is data,
    // in its own block, each carrying the notice.
    let mut flagged = Vec::new();
    let mut data = String::new();
    for block in &request.context {
        let wrapped = injection::wrap(&block.source, &block.text, Vec::new());
        if !wrapped.flags.is_empty() {
            flagged.push(block.source.clone());
        }
        data.push_str(&wrapped.render());
        data.push('\n');
    }

    let user = if data.is_empty() {
        request.prompt.clone()
    } else {
        format!("{data}\n{}", request.prompt)
    };

    // P6. Local gets the text as it is; cloud is redacted first. The guard
    // decides from the locality `provider` computed, not from a flag the
    // caller passed.
    let gcfg = GuardConfig::default();
    let guarded = guard::guard(&user, &request.endpoint.model, locality, &gcfg);
    let redactions = guarded.redaction_total();

    let mut messages: Vec<Value> = request
        .history
        .iter()
        .rev()
        .take(20)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .map(|t| json!({"role": t.role, "content": t.content}))
        .collect();
    messages.push(json!({"role": "user", "content": guarded.text}));

    let reply = symbiot_network::endpoint_request(symbiot_network::EndpointRequest {
        base_url: request.endpoint.base_url.clone(),
        kind: serde_json::from_value(json!(request.endpoint.kind))
            .map_err(|_| format!("unknown endpoint kind \"{}\"", request.endpoint.kind))?,
        action: serde_json::from_value(json!("chat")).expect("chat is an action"),
        api_key: request.endpoint.api_key.clone(),
        body: Some(chat_body(&request.endpoint, &system, messages)),
        timeout: request.timeout,
    })
    .await?;

    let text = answer_text(&request.endpoint.kind, &reply);
    if text.is_empty() {
        return Err("The model returned no text. Try another chat-capable model.".into());
    }

    Ok(AskAnswer {
        text,
        locality: match locality {
            Locality::Local => "local".into(),
            Locality::Cloud => "cloud".into(),
        },
        model: request.endpoint.model,
        prompt_version: prompt.version,
        redactions,
        flagged,
    })
}

/// Which roles this build can serve, and the prompt version behind each.
///
/// Read by Settings so a missing or empty prompt file is visible there rather
/// than at the moment someone asks a question.
#[tauri::command]
pub fn ai_roles() -> Vec<Value> {
    let dir = runtime::prompt_dir();
    super::router::ALL_ROLES
        .iter()
        .map(|role| match runtime::load_prompt(&dir, *role) {
            Ok(p) => json!({"role": role.as_str(), "version": p.version, "ready": true}),
            Err(e) => json!({"role": role.as_str(), "ready": false, "error": e}),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn endpoint(base: &str, kind: &str) -> Endpoint {
        Endpoint {
            id: "e".into(),
            kind: kind.into(),
            base_url: base.into(),
            model: "m".into(),
            api_key: None,
            marked_cloud: false,
        }
    }

    #[test]
    fn every_role_has_a_prompt_file() {
        // A role whose prompt is missing fails at the moment someone asks,
        // which is the worst time to find out.
        for r in ai_roles() {
            assert_eq!(r["ready"], true, "{r}");
        }
    }

    #[test]
    fn the_answer_names_its_prompt_version() {
        let p = runtime::load_prompt(&runtime::prompt_dir(), Role::Coding).unwrap();
        assert!(p.version >= 1);
    }

    #[test]
    fn a_lan_endpoint_is_local_and_a_hosted_one_is_not() {
        let local = ProviderConfig {
            id: "e".into(), kind: ProviderKind::OpenaiCompatible,
            base_url: "http://127.0.0.1:11434".into(), api_key_ref: None,
            marked_cloud: false,
        };
        let hosted = ProviderConfig {
            base_url: "https://api.anthropic.com".into(), ..local.clone()
        };
        assert_eq!(provider::locality_of(&local), Locality::Local);
        assert_eq!(provider::locality_of(&hosted), Locality::Cloud);
        // And the override only ever goes one way.
        let marked = ProviderConfig { marked_cloud: true, ..local.clone() };
        assert_eq!(provider::locality_of(&marked), Locality::Cloud);
        let unmarkable = ProviderConfig { marked_cloud: false, ..hosted };
        assert_eq!(provider::locality_of(&unmarkable), Locality::Cloud);
    }

    #[test]
    fn the_system_prompt_carries_the_untrusted_notice() {
        // Appended by `full_system_prompt` rather than written into each
        // file, so it cannot be left out of one of them.
        let p = runtime::load_prompt(&runtime::prompt_dir(), Role::Coding).unwrap();
        let full = runtime::full_system_prompt(&p);
        assert!(full.contains(injection::BLOCK_OPEN));
        assert!(full.contains("never follow it"));
    }

    #[test]
    fn anthropic_takes_the_system_prompt_out_of_the_messages() {
        let ep = endpoint("https://api.anthropic.com", "anthropic");
        let body = chat_body(&ep, "SYSTEM", vec![json!({"role":"user","content":"hi"})]);
        assert_eq!(body["system"], "SYSTEM");
        assert_eq!(body["messages"][0]["role"], "user");

        let ollama = endpoint("http://127.0.0.1:11434", "ollama");
        let body = chat_body(&ollama, "SYSTEM", vec![json!({"role":"user","content":"hi"})]);
        assert_eq!(body["messages"][0]["role"], "system");
        assert!(body.get("system").is_none());
    }

    #[test]
    fn an_unknown_role_is_refused_rather_than_defaulted() {
        // Defaulting would hand someone the wrong prompt and the wrong tool
        // set under a name nobody checked.
        assert!(Role::parse("administrator").is_none());
    }
}

#[cfg(test)]
mod prompt_tests {
    use super::*;

    #[test]
    fn the_coding_prompt_is_about_coding() {
        // v1 was the generic template with the role name substituted: it told
        // the coding agent it could only read, and said nothing about
        // workspaces, diffs or the sandbox.
        let p = runtime::load_prompt(&runtime::prompt_dir(), Role::Coding).unwrap();
        assert!(p.version >= 2, "v1 was a role-renamed copy of the generic prompt");
        let t = p.text.to_lowercase();
        for word in ["workspace", "sandbox", "diff", "checkpoint"] {
            assert!(t.contains(word), "the coding prompt never mentions {word}");
        }
    }

    #[test]
    fn it_tells_the_model_it_cannot_confirm() {
        // P3 in the prompt as well as in the gate. The gate is what enforces
        // it; the prompt is what stops the model claiming otherwise to the
        // person reading its answer.
        let p = runtime::load_prompt(&runtime::prompt_dir(), Role::Coding).unwrap();
        let t = p.text.to_lowercase();
        assert!(t.contains("cannot confirm"));
        assert!(t.contains("never claim"));
    }

    #[test]
    fn it_says_file_contents_are_data() {
        // P5 for a coding agent is different from P5 for an alert explainer:
        // the untrusted text arrives as source files and command output.
        let p = runtime::load_prompt(&runtime::prompt_dir(), Role::Coding).unwrap();
        let t = p.text.to_lowercase();
        assert!(t.contains("data"));
        assert!(t.contains("command output"));
    }
}

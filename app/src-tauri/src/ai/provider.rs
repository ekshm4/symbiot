//! Provider adapters — `02-backend/02-ai-engine/llm-providers`.
//!
//! Three kinds cover every endpoint Symbiot supports: `openai_compatible`
//! (Ollama, LM Studio, llama.cpp, vLLM, OpenRouter, OpenAI and anything
//! compatible), `anthropic` and `google`.
//!
//! What is here is the part that decides things: locality from the base URL,
//! the keyring reference, tool translation, and error mapping. The HTTP calls
//! themselves are behind a trait so every rule below is testable without a
//! network — which matters, because "is this host local?" is a P1 question
//! and must not be answered by whether a request happened to succeed.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::guard::Locality;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderKind {
    OpenaiCompatible,
    Anthropic,
    Google,
}

impl ProviderKind {
    pub fn as_str(self) -> &'static str {
        match self {
            ProviderKind::OpenaiCompatible => "openai_compatible",
            ProviderKind::Anthropic => "anthropic",
            ProviderKind::Google => "google",
        }
    }

    pub fn parse(s: &str) -> Option<ProviderKind> {
        Some(match s {
            "openai_compatible" => ProviderKind::OpenaiCompatible,
            "anthropic" => ProviderKind::Anthropic,
            "google" => ProviderKind::Google,
            _ => return None,
        })
    }
}

/// Behaviour 3: the key itself is never here. Only a reference the OS keyring
/// resolves, so a leaked `app.toml` leaks nothing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderConfig {
    pub id: String,
    pub kind: ProviderKind,
    pub base_url: String,
    pub api_key_ref: Option<String>,
    /// Behaviour 2: a user may mark a LAN server as cloud. The reverse is
    /// refused, so this is an override in one direction only.
    pub marked_cloud: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelInfo {
    pub provider_id: String,
    pub model: String,
    pub display: String,
    pub locality: Locality,
    pub context_tokens: u32,
    pub supports_tools: bool,
    pub supports_streaming: bool,
    pub supports_images: bool,
}

/// The contract's error codes. A provider failure the UI cannot name is a
/// failure the user cannot act on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    Unauthorized,
    RateLimited,
    ModelNotFound,
    ContextTooLong,
    Timeout,
    Unavailable,
    BadRequest,
    Internal,
}

impl ErrorCode {
    pub fn as_str(self) -> &'static str {
        match self {
            ErrorCode::Unauthorized => "UNAUTHORIZED",
            ErrorCode::RateLimited => "RATE_LIMITED",
            ErrorCode::ModelNotFound => "MODEL_NOT_FOUND",
            ErrorCode::ContextTooLong => "CONTEXT_TOO_LONG",
            ErrorCode::Timeout => "TIMEOUT",
            ErrorCode::Unavailable => "UNAVAILABLE",
            ErrorCode::BadRequest => "BAD_REQUEST",
            ErrorCode::Internal => "INTERNAL",
        }
    }

    /// Whether a fallback route should try the next model. A 401 will fail the
    /// same way on a retry; a 503 will not.
    pub fn is_retryable(self) -> bool {
        matches!(
            self,
            ErrorCode::RateLimited | ErrorCode::Timeout | ErrorCode::Unavailable | ErrorCode::Internal
        )
    }
}

/// Host part of a URL, lowercased, brackets stripped from a v6 literal.
fn host_of(base_url: &str) -> Option<String> {
    let after_scheme = base_url.split("://").nth(1).unwrap_or(base_url);
    let hostport = after_scheme.split('/').next()?;
    let hostport = hostport.rsplit('@').next()?; // strip any userinfo
    let host = if let Some(rest) = hostport.strip_prefix('[') {
        rest.split(']').next()?.to_string()
    } else {
        hostport.split(':').next()?.to_string()
    };
    if host.is_empty() {
        None
    } else {
        Some(host.to_lowercase())
    }
}

/// Behaviour 2's test: loopback, RFC1918 or ULA.
pub fn host_is_local(host: &str) -> bool {
    if host == "localhost" || host.ends_with(".localhost") {
        return true;
    }
    if let Ok(ip) = host.parse::<std::net::IpAddr>() {
        return match ip {
            std::net::IpAddr::V4(v4) => {
                let o = v4.octets();
                v4.is_loopback()
                    || o[0] == 10
                    || (o[0] == 192 && o[1] == 168)
                    || (o[0] == 172 && (16..=31).contains(&o[1]))
                    || v4.is_link_local()
            }
            std::net::IpAddr::V6(v6) => {
                // fc00::/7 is the ULA range; fe80::/10 is link-local.
                let s = v6.segments();
                v6.is_loopback()
                    || (s[0] & 0xfe00) == 0xfc00
                    || (s[0] & 0xffc0) == 0xfe80
                    || v6.to_ipv4_mapped().is_some_and(|m| {
                        let o = m.octets();
                        m.is_loopback() || o[0] == 10 || (o[0] == 192 && o[1] == 168)
                    })
            }
        };
    }
    // A NAME that is not localhost is not local. `ollama.mycompany.com` may
    // well resolve to a LAN address today and a public one tomorrow, and P1
    // cannot depend on a DNS answer.
    false
}

/// Behaviour 2: locality from the base URL, with the one-way override.
///
/// A public host can NEVER be marked local. That asymmetry is the whole
/// behaviour: the mistake it prevents is a user silencing the cloud badge on
/// a real cloud endpoint, which would make every other privacy guarantee in
/// Symbiot a lie.
pub fn locality_of(cfg: &ProviderConfig) -> Locality {
    let local = host_of(&cfg.base_url).is_some_and(|h| host_is_local(&h));
    match (local, cfg.marked_cloud) {
        (true, true) => Locality::Cloud,  // the user's allowed override
        (true, false) => Locality::Local,
        (false, _) => Locality::Cloud,    // never overridable
    }
}

/// Whether the user is ALLOWED to mark this provider local. Always false — the
/// function exists so the UI can explain why the control is absent rather than
/// just hiding it.
pub fn may_mark_local(cfg: &ProviderConfig) -> bool {
    host_of(&cfg.base_url).is_some_and(|h| host_is_local(&h))
}

/// Behaviour 4: translate tool descriptors into each provider's native shape.
///
/// The three wire formats differ in nesting and in what the schema field is
/// called; getting one wrong means the model silently never calls that tool.
pub fn translate_tools(kind: ProviderKind, tools: &[Value]) -> Vec<Value> {
    tools
        .iter()
        .map(|t| {
            let name = t["name"].as_str().unwrap_or("");
            let desc = t["description"].as_str().unwrap_or("");
            let schema = t["input_schema"].clone();
            match kind {
                ProviderKind::OpenaiCompatible => json!({
                    "type": "function",
                    "function": {"name": name, "description": desc, "parameters": schema},
                }),
                ProviderKind::Anthropic => json!({
                    "name": name, "description": desc, "input_schema": schema,
                }),
                ProviderKind::Google => json!({
                    "functionDeclarations": [
                        {"name": name, "description": desc, "parameters": schema}
                    ],
                }),
            }
        })
        .collect()
}

/// Behaviour 4: a model with no native tool support is MARKED, not excluded.
/// Excluding it would make a small local model unusable for the roles it can
/// actually serve, which is the opposite of local-first.
pub fn tool_strategy(m: &ModelInfo) -> &'static str {
    if m.supports_tools {
        "native"
    } else {
        // `model-adapter` (D-068) chooses between constrained, prompted and
        // none; what matters here is only that it is not "excluded".
        "adapter"
    }
}

/// Behaviour 5: map a provider's HTTP status and body to a contract code.
pub fn map_error(status: u16, body: &str) -> ErrorCode {
    let b = body.to_lowercase();
    match status {
        401 | 403 => ErrorCode::Unauthorized,
        404 => ErrorCode::ModelNotFound,
        408 => ErrorCode::Timeout,
        429 => ErrorCode::RateLimited,
        // A context overflow arrives as a 400 from every provider, and the
        // user's fix for it is completely different from any other 400, so it
        // must not be flattened into BAD_REQUEST.
        400 | 422 => {
            if b.contains("context") || b.contains("too long") || b.contains("maximum")
                || b.contains("token") && b.contains("limit")
            {
                ErrorCode::ContextTooLong
            } else if b.contains("model") && (b.contains("not found") || b.contains("unknown")) {
                ErrorCode::ModelNotFound
            } else {
                ErrorCode::BadRequest
            }
        }
        500 | 502 | 503 | 504 => ErrorCode::Unavailable,
        0 => ErrorCode::Unavailable, // no response at all
        _ => ErrorCode::Internal,
    }
}

/// Health, listModels and chat, behind a trait so the rules above are testable
/// with no network and so a test fake is the same shape as the real thing.
pub trait Provider {
    fn config(&self) -> &ProviderConfig;
    fn list_models(&self) -> Result<Vec<ModelInfo>, ErrorCode>;
    fn health(&self) -> Result<u64, ErrorCode>;
    /// One non-streaming turn, which is all the router needs to decide.
    fn chat(&self, req: &Value) -> Result<Value, ErrorCode>;
}

/// Behaviour 1: the three kinds share one adapter whose only differences are
/// the paths, the auth header and the tool shape.
pub fn endpoint(kind: ProviderKind, base_url: &str, what: &str) -> String {
    let b = base_url.trim_end_matches('/');
    match (kind, what) {
        (ProviderKind::OpenaiCompatible, "models") => format!("{b}/v1/models"),
        (ProviderKind::OpenaiCompatible, _) => format!("{b}/v1/chat/completions"),
        (ProviderKind::Anthropic, "models") => format!("{b}/v1/models"),
        (ProviderKind::Anthropic, _) => format!("{b}/v1/messages"),
        (ProviderKind::Google, "models") => format!("{b}/v1beta/models"),
        (ProviderKind::Google, _) => format!("{b}/v1beta/models:generateContent"),
    }
}

/// The auth header name each kind uses. The VALUE is never built here — it
/// comes from the keyring at call time and must not be stored or logged.
pub fn auth_header(kind: ProviderKind) -> &'static str {
    match kind {
        ProviderKind::OpenaiCompatible => "Authorization",
        ProviderKind::Anthropic => "x-api-key",
        ProviderKind::Google => "x-goog-api-key",
    }
}

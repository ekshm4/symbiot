//! `02-backend/02-ai-engine` — `llm-providers` (5) and `model-router` (4).

use serde_json::json;
use symbiot_app_lib::ai::guard::Locality;
use symbiot_app_lib::ai::provider::*;
use symbiot_app_lib::ai::router::*;

fn pcfg(id: &str, kind: ProviderKind, url: &str) -> ProviderConfig {
    ProviderConfig {
        id: id.into(),
        kind,
        base_url: url.into(),
        api_key_ref: None,
        marked_cloud: false,
    }
}

fn model(pid: &str, name: &str, loc: Locality, tools: bool) -> ModelInfo {
    ModelInfo {
        provider_id: pid.into(),
        model: name.into(),
        display: name.into(),
        locality: loc,
        context_tokens: 8192,
        supports_tools: tools,
        supports_streaming: true,
        supports_images: false,
    }
}

// =============================================================== llm-providers

/// 1. The three provider kinds each have their endpoints, auth header and
///    tool shape.
#[test]
fn three_adapters() {
    for (kind, s) in [
        (ProviderKind::OpenaiCompatible, "openai_compatible"),
        (ProviderKind::Anthropic, "anthropic"),
        (ProviderKind::Google, "google"),
    ] {
        assert_eq!(kind.as_str(), s);
        assert_eq!(ProviderKind::parse(s), Some(kind));
    }
    assert_eq!(ProviderKind::parse("ollama"), None, "a kind nobody defined is not silently openai");

    // The paths differ per kind, and a trailing slash in the configured URL
    // must not produce a double slash.
    assert_eq!(
        endpoint(ProviderKind::OpenaiCompatible, "http://127.0.0.1:11434/", "chat"),
        "http://127.0.0.1:11434/v1/chat/completions"
    );
    assert_eq!(
        endpoint(ProviderKind::OpenaiCompatible, "http://127.0.0.1:11434", "models"),
        "http://127.0.0.1:11434/v1/models"
    );
    assert_eq!(
        endpoint(ProviderKind::Anthropic, "https://api.anthropic.com", "chat"),
        "https://api.anthropic.com/v1/messages"
    );
    assert!(endpoint(ProviderKind::Google, "https://x", "chat").contains("generateContent"));

    // Each kind's auth header is different; sending the wrong one is a 401
    // the user cannot diagnose.
    assert_eq!(auth_header(ProviderKind::OpenaiCompatible), "Authorization");
    assert_eq!(auth_header(ProviderKind::Anthropic), "x-api-key");
    assert_eq!(auth_header(ProviderKind::Google), "x-goog-api-key");
    assert_ne!(
        auth_header(ProviderKind::Anthropic),
        auth_header(ProviderKind::OpenaiCompatible)
    );
}

/// 2. Locality comes from the base URL; a LAN server may be marked cloud, a
///    public host may NEVER be marked local.
#[test]
fn locality_rules() {
    for local in [
        "http://localhost:11434",
        "http://127.0.0.1:11434",
        "http://[::1]:11434",
        "http://10.0.0.5:8000",
        "http://192.168.1.20:1234",
        "http://172.16.4.4:8080",
        "http://[fd00::1]:8000",
    ] {
        let c = pcfg("p", ProviderKind::OpenaiCompatible, local);
        assert_eq!(locality_of(&c), Locality::Local, "{local} should be local");
        assert!(may_mark_local(&c), "{local}");
    }

    for cloud in [
        "https://api.openai.com",
        "https://api.anthropic.com",
        "https://openrouter.ai/api",
        "http://8.8.8.8:11434",
        "http://ollama.mycompany.com:11434",
        "http://172.32.0.1:8000",
    ] {
        let c = pcfg("p", ProviderKind::OpenaiCompatible, cloud);
        assert_eq!(locality_of(&c), Locality::Cloud, "{cloud} should be cloud");
        // The refusal that matters: a user cannot silence the cloud badge on
        // a real cloud endpoint, which would make every other privacy
        // guarantee in Symbiot a lie.
        assert!(!may_mark_local(&c), "{cloud} must not be markable local");
    }

    // A name that is not localhost is NOT local even if it might resolve to a
    // LAN address — P1 cannot depend on a DNS answer that may change.
    assert!(!host_is_local("ollama.lan"));
    assert!(!host_is_local("my-nas.local"));
    assert!(host_is_local("localhost"));

    // 172.32 is outside the private range; 172.16-31 is inside it.
    assert!(host_is_local("172.31.255.254"));
    assert!(!host_is_local("172.32.0.1"));
    assert!(!host_is_local("11.0.0.1"));

    // The allowed one-way override: a LAN server marked cloud IS cloud.
    let mut lan = pcfg("p", ProviderKind::OpenaiCompatible, "http://192.168.1.20:1234");
    lan.marked_cloud = true;
    assert_eq!(locality_of(&lan), Locality::Cloud, "the user's override is honoured");

    // And the reverse is impossible: NO combination of flags makes a public
    // host local. The first version of this only checked marked_cloud=false,
    // which left the interesting case — the flag SET on a public host —
    // untested, so a change reinterpreting the flag as "mark local" would
    // have passed.
    for marked in [false, true] {
        let mut pub_host = pcfg("p", ProviderKind::Anthropic, "https://api.anthropic.com");
        pub_host.marked_cloud = marked;
        assert_eq!(
            locality_of(&pub_host),
            Locality::Cloud,
            "a public host must stay cloud with marked_cloud = {marked}"
        );
        assert!(!may_mark_local(&pub_host));
    }

    // Userinfo in the URL must not be read as the host.
    assert_eq!(
        locality_of(&pcfg("p", ProviderKind::OpenaiCompatible, "http://user@127.0.0.1:11434")),
        Locality::Local
    );
    assert_eq!(
        locality_of(&pcfg("p", ProviderKind::OpenaiCompatible, "http://127.0.0.1@evil.test/")),
        Locality::Cloud,
        "the host is after the @, not before it"
    );
}

/// 3. Keys live in the OS keyring and are only referenced.
#[test]
fn keys_in_keyring() {
    let mut c = pcfg("openai", ProviderKind::OpenaiCompatible, "https://api.openai.com");
    c.api_key_ref = Some("symbiot/ai/openai".into());

    // The config carries a REFERENCE, and the struct has nowhere to put a key
    // even if someone wanted to — a leaked app.toml leaks nothing.
    let json = serde_json::to_string(&c).expect("serialises");
    assert!(json.contains("symbiot/ai/openai"), "{json}");
    assert!(!json.contains("sk-"), "{json}");
    let fields: serde_json::Value = serde_json::from_str(&json).expect("object");
    let keys: Vec<&String> = fields.as_object().expect("object").keys().collect();
    for k in &keys {
        assert!(
            !k.contains("api_key") || k.as_str() == "api_key_ref",
            "the only key-ish field may be the reference, found {k}"
        );
    }

    // A local provider needs no key at all, and that is not an error state.
    let local = pcfg("ollama", ProviderKind::OpenaiCompatible, "http://127.0.0.1:11434");
    assert!(local.api_key_ref.is_none());
    assert_eq!(locality_of(&local), Locality::Local);
}

/// 4. Tools are translated to each provider's native format; a model without
///    native tool support is MARKED, not excluded.
#[test]
fn tool_translation() {
    let tools = vec![json!({
        "name": "destinations.list",
        "description": "Lists the places this machine has connected to.",
        "input_schema": {"type": "object", "properties": {"limit": {"type": "integer"}}},
    })];

    let oai = translate_tools(ProviderKind::OpenaiCompatible, &tools);
    assert_eq!(oai[0]["type"], "function");
    assert_eq!(oai[0]["function"]["name"], "destinations.list");
    // OpenAI calls the schema `parameters`; sending `input_schema` means the
    // model silently never calls the tool.
    assert_eq!(oai[0]["function"]["parameters"]["type"], "object");
    assert!(oai[0]["function"]["description"].as_str().expect("desc").contains("connected"));

    let ant = translate_tools(ProviderKind::Anthropic, &tools);
    assert_eq!(ant[0]["name"], "destinations.list", "flat, not nested under function");
    assert_eq!(ant[0]["input_schema"]["type"], "object");
    assert!(ant[0].get("function").is_none());

    let goo = translate_tools(ProviderKind::Google, &tools);
    assert_eq!(goo[0]["functionDeclarations"][0]["name"], "destinations.list");
    assert_eq!(goo[0]["functionDeclarations"][0]["parameters"]["type"], "object");

    // The three shapes must genuinely differ, or one of them is wrong.
    assert_ne!(oai[0], ant[0]);
    assert_ne!(ant[0], goo[0]);

    // The schema survives the translation in every shape — a tool with no
    // parameters would be called with none.
    for v in [&oai[0], &ant[0], &goo[0]] {
        let s = serde_json::to_string(v).expect("json");
        assert!(s.contains("\"limit\""), "the schema was lost: {s}");
    }

    // Behaviour 4's second half: no native tools means the adapter strategy,
    // NOT exclusion. Excluding it would make a small local model unusable for
    // the roles it can serve, which is the opposite of local-first.
    assert_eq!(tool_strategy(&model("p", "gpt-4o", Locality::Cloud, true)), "native");
    assert_eq!(tool_strategy(&model("p", "tinyllama", Locality::Local, false)), "adapter");
    assert_ne!(tool_strategy(&model("p", "tinyllama", Locality::Local, false)), "excluded");
}

/// 5. Provider errors map to the contract's codes.
#[test]
fn error_mapping() {
    assert_eq!(map_error(401, ""), ErrorCode::Unauthorized);
    assert_eq!(map_error(403, ""), ErrorCode::Unauthorized);
    assert_eq!(map_error(429, "slow down"), ErrorCode::RateLimited);
    assert_eq!(map_error(404, ""), ErrorCode::ModelNotFound);
    assert_eq!(map_error(408, ""), ErrorCode::Timeout);
    assert_eq!(map_error(503, ""), ErrorCode::Unavailable);
    assert_eq!(map_error(500, ""), ErrorCode::Unavailable);
    assert_eq!(map_error(0, "connection refused"), ErrorCode::Unavailable);
    assert_eq!(map_error(418, ""), ErrorCode::Internal);

    // A context overflow arrives as a 400 from every provider, and the user's
    // fix for it is completely different from any other 400, so it must not
    // be flattened into BAD_REQUEST.
    assert_eq!(
        map_error(400, "This model's maximum context length is 8192 tokens"),
        ErrorCode::ContextTooLong
    );
    assert_eq!(
        map_error(400, "prompt is too long: 9000 tokens"),
        ErrorCode::ContextTooLong
    );
    assert_eq!(map_error(400, "invalid 'temperature'"), ErrorCode::BadRequest);
    assert_eq!(
        map_error(400, "model llama9 not found"),
        ErrorCode::ModelNotFound,
        "a 400 naming a missing model is a missing model"
    );

    // Every code has a wire name, and they are distinct.
    let all = [
        ErrorCode::Unauthorized, ErrorCode::RateLimited, ErrorCode::ModelNotFound,
        ErrorCode::ContextTooLong, ErrorCode::Timeout, ErrorCode::Unavailable,
        ErrorCode::BadRequest, ErrorCode::Internal,
    ];
    let mut names: Vec<&str> = all.iter().map(|c| c.as_str()).collect();
    let n = names.len();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), n, "two codes share a wire name");

    // Retryability drives fallback: a 401 will fail the same way on the next
    // model's turn only if the key is shared, but a 503 is worth retrying.
    assert!(ErrorCode::Unavailable.is_retryable());
    assert!(ErrorCode::Timeout.is_retryable());
    assert!(ErrorCode::RateLimited.is_retryable());
    assert!(!ErrorCode::Unauthorized.is_retryable(), "a bad key is not a transient fault");
    assert!(!ErrorCode::ContextTooLong.is_retryable(), "the same prompt is still too long");
    assert!(!ErrorCode::BadRequest.is_retryable());
}

// ================================================================ model-router

/// 1. With exactly one model configured, all roles route to it.
#[test]
fn single_model_default() {
    let one = vec![model("ollama", "llama3", Locality::Local, true)];
    let routes = Router::implicit_routes(&one);
    assert_eq!(routes.len(), ALL_ROLES.len(), "every role gets the one model");
    for r in &routes {
        assert_eq!(r.models.len(), 1);
        assert_eq!(r.models[0].model, "llama3");
        // Behaviour 3: even the implicit routes default to cloud off.
        assert!(!r.allow_cloud, "{:?} must not default to cloud", r.role);
    }

    let router = Router::new(one.clone(), routes);
    for role in ALL_ROLES {
        assert!(router.available(role), "{role:?} should be available");
        assert_eq!(router.resolve(role).expect("resolves")[0].model, "llama3");
    }

    // Two models do NOT get implicit routes — with a choice to make, guessing
    // would route a cheap local model's work to an expensive cloud one.
    let two = vec![
        model("ollama", "llama3", Locality::Local, true),
        model("openai", "gpt-4o", Locality::Cloud, true),
    ];
    assert!(Router::implicit_routes(&two).is_empty());

    // A single CLOUD model is not implicitly used: no route means no
    // allow_cloud, and the default is false.
    let cloud_only = vec![model("openai", "gpt-4o", Locality::Cloud, true)];
    let router = Router::new(cloud_only, Vec::new());
    assert!(!router.available(Role::Explain));
    assert_eq!(router.resolve(Role::Explain), Err(Unavailable::CloudNotAllowed));

    // A single LOCAL model with no explicit route IS used — this is the
    // Ollama-user path, and making them write seven routes would stop the
    // feature being used at all.
    let router = Router::new(one, Vec::new());
    assert!(router.available(Role::Explain));
}

/// 2. A role with no allowed model reports unavailable.
#[test]
fn unavailable_role() {
    let cat = vec![
        model("ollama", "llama3", Locality::Local, true),
        model("openai", "gpt-4o", Locality::Cloud, true),
    ];

    // Nothing configured at all.
    let empty = Router::new(Vec::new(), Vec::new());
    assert!(!empty.available(Role::Explain));
    assert_eq!(empty.resolve(Role::Explain), Err(Unavailable::NoModels));

    // A route with an empty model list.
    let r = Router::new(cat.clone(), vec![RouteConfig::new(Role::Operator, vec![])]);
    assert_eq!(r.resolve(Role::Operator), Err(Unavailable::NoModels));
    assert!(!r.available(Role::Operator));

    // A cloud-only route with cloud off: unavailable, and specifically BECAUSE
    // of cloud — the UI has to be able to offer the right fix.
    let cloud_route = RouteConfig::new(
        Role::Coding,
        vec![ModelRef { provider_id: "openai".into(), model: "gpt-4o".into() }],
    );
    let r = Router::new(cat.clone(), vec![cloud_route.clone()]);
    assert_eq!(r.resolve(Role::Coding), Err(Unavailable::CloudNotAllowed));

    // Turning cloud on for that role makes it available, and only that role.
    let mut allowed = cloud_route.clone();
    allowed.allow_cloud = true;
    let r = Router::new(cat.clone(), vec![allowed, RouteConfig::new(Role::Explain, vec![])]);
    assert!(r.available(Role::Coding));
    assert!(!r.available(Role::Explain), "enabling one role must not enable another");

    // A stale route naming a model that is gone says so, rather than looking
    // like a working route with one fewer model.
    let stale = RouteConfig::new(
        Role::Explain,
        vec![ModelRef { provider_id: "ollama".into(), model: "deleted-model".into() }],
    );
    let r = Router::new(cat.clone(), vec![stale]);
    assert_eq!(
        r.resolve(Role::Explain),
        Err(Unavailable::ModelMissing("ollama/deleted-model".into()))
    );

    // A mixed fallback route with cloud off keeps the local model and drops
    // the cloud one — partial availability is still availability.
    let mut mixed = RouteConfig::new(
        Role::Summarize,
        vec![
            ModelRef { provider_id: "openai".into(), model: "gpt-4o".into() },
            ModelRef { provider_id: "ollama".into(), model: "llama3".into() },
        ],
    );
    mixed.mode = Mode::Fallback;
    let r = Router::new(cat, vec![mixed]);
    let got = r.resolve(Role::Summarize).expect("the local model is still usable");
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].model, "llama3");
    assert!(r.available(Role::Summarize));
}

/// 3. `allow_cloud` defaults to false for every role, and enabling it comes
///    with an explanation of what would leave.
#[test]
fn allow_cloud_default_false() {
    for role in ALL_ROLES {
        let r = RouteConfig::new(role, vec![]);
        assert!(!r.allow_cloud, "{role:?} defaults to cloud ON");
    }

    // A file that OMITS allow_cloud must parse as false, never as whatever
    // the struct happened to hold.
    let (routes, _) = routes_from_toml(
        "[[ai.routes]]\nrole = \"explain\"\nmode = \"single\"\n\
         models = [{ provider_id = \"openai\", model = \"gpt-4o\" }]\n",
    );
    assert_eq!(routes.len(), 1);
    assert!(!routes[0].allow_cloud, "a missing key means false");

    // And a typo must not enable it.
    for bad in ["TRUE", "yes", "1", "\"true\""] {
        let (routes, _) = routes_from_toml(&format!(
            "[[ai.routes]]\nrole = \"explain\"\nallow_cloud = {bad}\n"
        ));
        assert!(!routes[0].allow_cloud, "{bad} should not enable cloud");
    }
    let (routes, _) = routes_from_toml("[[ai.routes]]\nrole = \"explain\"\nallow_cloud = true\n");
    assert!(routes[0].allow_cloud, "the actual value still works");

    // The explanation names the model, the provider and what is removed, and
    // is honest about what is NOT removed by default.
    let m = model("openai", "gpt-4o", Locality::Cloud, true);
    let e = cloud_explanation(Role::Explain, &m, false);
    assert!(e.contains("explain"), "{e}");
    assert!(e.contains("gpt-4o") && e.contains("openai"), "{e}");
    assert!(e.contains("Secrets are removed"), "{e}");
    assert!(e.contains("NOT replaced"), "it must admit what stays: {e}");
    let masked = cloud_explanation(Role::Explain, &m, true);
    assert!(masked.contains("Hostnames, usernames and private addresses are replaced"), "{masked}");
    assert!(!masked.contains("NOT replaced"), "{masked}");
    assert_ne!(e, masked, "the explanation must reflect the actual setting");
}

/// 4. Routes round-trip through `app.toml`'s `[[ai.routes]]`.
#[test]
fn routes_persisted() {
    let mut a = RouteConfig::new(
        Role::Operator,
        vec![ModelRef { provider_id: "ollama".into(), model: "llama3".into() }],
    );
    a.mode = Mode::Fallback;
    let mut b = RouteConfig::new(
        Role::PlanReview,
        vec![ModelRef { provider_id: "openai".into(), model: "gpt-4o".into() }],
    );
    b.allow_cloud = true;
    b.mode = Mode::PlanReview;

    let toml = routes_to_toml(&[a.clone(), b.clone()]);
    assert!(toml.contains("[[ai.routes]]"), "{toml}");
    assert!(toml.contains("role = \"operator\""), "{toml}");
    assert!(toml.contains("mode = \"fallback\""), "{toml}");
    assert!(toml.contains("allow_cloud = false"), "{toml}");
    assert!(toml.contains("allow_cloud = true"), "{toml}");

    let (back, problems) = routes_from_toml(&toml);
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(back, vec![a, b], "a route must survive a round trip unchanged");

    // A malformed entry is skipped WITH a reason rather than defaulting to
    // something permissive.
    let (routes, problems) = routes_from_toml(
        "[[ai.routes]]\nrole = \"not_a_role\"\nallow_cloud = true\n\
         [[ai.routes]]\nrole = \"explain\"\n",
    );
    assert_eq!(routes.len(), 1, "the bad one is dropped: {routes:?}");
    assert_eq!(routes[0].role, Role::Explain);
    assert_eq!(problems.len(), 1, "and it is reported");

    // Every role name round-trips, so a route cannot be silently lost by a
    // name the parser does not know.
    for role in ALL_ROLES {
        assert_eq!(Role::parse(role.as_str()), Some(role), "{role:?}");
        let (back, _) = routes_from_toml(&routes_to_toml(&[RouteConfig::new(role, vec![])]));
        assert_eq!(back[0].role, role);
    }
}

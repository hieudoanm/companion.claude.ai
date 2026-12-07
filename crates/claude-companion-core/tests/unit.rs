use claude_companion_core::agents::open_code as opencode;
use claude_companion_core::providers::{self, ProviderId};
use claude_companion_core::types::{ModelEntry, ProviderModelInfo};
use serde_json::json;
use std::collections::BTreeMap;

fn model(id: &str) -> ModelEntry {
    ModelEntry {
        id: id.into(),
        owned_by: Some("TestProv".into()),
        context_length: Some(8192),
        providers: BTreeMap::from([(
            "groq".to_string(),
            ProviderModelInfo {
                key_label: None,
                upstream_model: Some(id.into()),
            },
        )]),
    }
}

#[test]
fn registry_ids_are_unique_and_parseable() {
    let mut seen = std::collections::HashSet::new();
    for def in providers::all() {
        assert!(seen.insert(def.id), "duplicate provider id");
        assert_eq!(ProviderId::parse(def.id.as_str()), Some(def.id));
        // Remote providers must be TLS; loopback http is allowed for
        // local servers (Ollama, LM Studio).
        assert!(
            def.base_url.starts_with("https://")
                || def.base_url.starts_with("http://localhost")
                || def.base_url.starts_with("http://127.0.0.1")
        );
        assert!(!def.env_key.is_empty());
    }
}

#[test]
fn models_map_puts_default_first() {
    let models = vec![model("b-model"), model("a-model")];
    let map = opencode::models_map(&models, Some("a-model"));
    let keys: Vec<&String> = map.keys().collect();
    assert_eq!(keys[0], "a-model");
    assert_eq!(keys.len(), 2);
    assert_eq!(map["a-model"]["limit"]["context"], json!(8192));
}

#[test]
fn provider_fragment_sets_baseurl_and_model() {
    let models = vec![model("m1")];
    let frag = opencode::provider_fragment("http://127.0.0.1:8787", &models, Some("m1"));
    assert_eq!(frag["model"], json!("claude-companion/m1"));
    assert_eq!(
        frag["provider"]["claude-companion"]["options"]["baseURL"],
        json!("http://127.0.0.1:8787/v1")
    );
    // apiKey must be absent, not null — opencode's schema requires a string
    // and skips the whole provider entry on `null`.
    assert!(frag["provider"]["claude-companion"]["options"]
        .get("apiKey")
        .is_none());
    assert!(frag["provider"]["claude-companion"]["models"]["m1"].is_object());
}

#[test]
fn merge_config_preserves_other_providers() {
    let existing = json!({
        "model": "ollama/qwen",
        "provider": {
            "ollama": { "models": {} },
            "claude-companion": { "options": { "apiKey": "stale", "baseURL": "http://old" } }
        }
    });
    let fragment = opencode::provider_fragment("http://127.0.0.1:8787", &[model("m1")], Some("m1"));
    let merged = opencode::merge_config(&existing, &fragment);
    // ollama provider survives; claude-companion options replaced wholesale.
    assert!(merged["provider"]["ollama"].is_object());
    assert_eq!(
        merged["provider"]["claude-companion"]["options"]["baseURL"],
        json!("http://127.0.0.1:8787/v1")
    );
    // The whole provider entry is replaced, so the stale apiKey is gone too.
    assert!(merged["provider"]["claude-companion"]["options"]
        .get("apiKey")
        .is_none());
    assert_eq!(merged["model"], json!("claude-companion/m1"));
}

#[test]
fn auth_fragment_shape() {
    let auth = opencode::auth_fragment();
    assert_eq!(auth["claude-companion"]["type"], json!("api"));
    assert_eq!(
        auth["claude-companion"]["key"],
        json!(opencode::LOCAL_API_KEY)
    );
}

#[test]
fn provider_fragment_without_default_has_no_model_key() {
    let models = vec![model("m1")];
    let frag = opencode::provider_fragment("http://127.0.0.1:8787", &models, None);
    // No default -> opencode keeps the user's existing top-level model.
    assert!(frag.get("model").is_none());
    assert!(frag["provider"]["claude-companion"]["models"]["m1"].is_object());
}

#[test]
fn models_map_uses_default_context_when_missing() {
    let mut m = model("ctx-less");
    m.context_length = None;
    let map = opencode::models_map(&[m], None);
    assert_eq!(map["ctx-less"]["limit"]["context"], json!(128_000));
    assert_eq!(map["ctx-less"]["limit"]["output"], json!(8192));
}

#[test]
fn merge_config_ignores_non_object_fragment() {
    let existing = json!({"model": "keep/me"});
    let merged = opencode::merge_config(&existing, &json!("not an object"));
    // Nothing to merge — existing config returned unchanged.
    assert_eq!(merged["model"], json!("keep/me"));
}

#[test]
fn provider_ids_serialize_as_canonical_str_ids() {
    // Serde ids now match as_str() — e.g. ReArt is "reka", not "re-art".
    assert_eq!(
        serde_json::to_string(&ProviderId::OllamaCloud).unwrap(),
        "\"ollama-cloud\""
    );
    assert_eq!(
        serde_json::to_string(&ProviderId::ReArt).unwrap(),
        "\"reka\""
    );
    assert_eq!(
        ProviderId::parse("ollama-cloud"),
        Some(ProviderId::OllamaCloud)
    );
    assert_eq!(ProviderId::parse("bogus"), None);
    // Legacy kebab-case names still deserialize (keys.json compat).
    assert_eq!(
        serde_json::from_str::<ProviderId>("\"re-art\"").unwrap(),
        ProviderId::ReArt
    );
}

//! Claude Code integration — writes the `env` block of
//! `~/.claude/settings.json` so the `claude` CLI routes its Anthropic
//! Messages API calls through the local proxy (`POST /v1/messages`,
//! translated to OpenAI Chat Completions upstream). The proxy needs no
//! real auth, so the token is a fixed placeholder.

use serde_json::{json, Map, Value};
use std::path::PathBuf;

/// Bearer token Claude Code sends; the local server ignores it.
pub const LOCAL_API_KEY: &str = "claude-companion-local";

/// Directory holding Claude Code settings. `CLAUDE_CONFIG_DIR` overrides
/// the default `~/.claude`.
pub fn config_dir() -> PathBuf {
    std::env::var_os("CLAUDE_CONFIG_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            dirs::home_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join(".claude")
        })
}

pub fn config_path() -> PathBuf {
    config_dir().join("settings.json")
}

/// The `env` object Claude Code needs. Every model alias points at the
/// same catalog model so the built-in model picker can't select a
/// `claude-*` name the proxy doesn't know. `context_window` feeds
/// `CLAUDE_CODE_AUTO_COMPACT_WINDOW` so compaction triggers at the real
/// upstream limit instead of Anthropic's default.
pub fn env_fragment(
    base_url: &str,
    model: &str,
    context_window: Option<u64>,
) -> Map<String, Value> {
    let mut env = Map::new();
    let window = context_window.unwrap_or(128_000);
    for (k, v) in [
        (
            "ANTHROPIC_BASE_URL",
            base_url.trim_end_matches('/').to_string(),
        ),
        ("ANTHROPIC_AUTH_TOKEN", LOCAL_API_KEY.to_string()),
        ("ANTHROPIC_MODEL", model.to_string()),
        ("ANTHROPIC_SMALL_FAST_MODEL", model.to_string()),
        ("ANTHROPIC_DEFAULT_OPUS_MODEL", model.to_string()),
        ("ANTHROPIC_DEFAULT_SONNET_MODEL", model.to_string()),
        ("ANTHROPIC_DEFAULT_HAIKU_MODEL", model.to_string()),
        ("CLAUDE_CODE_AUTO_COMPACT_WINDOW", window.to_string()),
        // The routed models aren't Anthropic's, so auto mode's server-side
        // review can't run behind this gateway — Claude Code falls back to
        // its local classifier instead of erroring.
        ("CLAUDE_CODE_AUTO_MODE_SERVER", "0".to_string()),
    ] {
        env.insert(k.to_string(), json!(v));
    }
    env
}

/// Full settings.json fragment to merge into the user's file.
pub fn settings_fragment(base_url: &str, model: &str, context_window: Option<u64>) -> Value {
    json!({ "env": Value::Object(env_fragment(base_url, model, context_window)) })
}

/// Merge `fragment` into existing settings. Unlike the OpenCode merge,
/// `env` is merged key-by-key so unrelated env vars the user set are
/// preserved; every other top-level key is replaced wholesale.
pub fn merge_settings(existing: &Value, fragment: &Value) -> Value {
    let mut base = existing.clone();
    let Some(b) = base.as_object_mut() else {
        return fragment.clone();
    };
    let Some(f) = fragment.as_object() else {
        return base;
    };
    for (k, v) in f {
        if k == "env" {
            let env = b.entry("env".to_string()).or_insert_with(|| json!({}));
            if let (Some(eb), Some(fe)) = (env.as_object_mut(), v.as_object()) {
                for (ek, ev) in fe {
                    eb.insert(ek.clone(), ev.clone());
                }
            }
        } else {
            b.insert(k.clone(), v.clone());
        }
    }
    base
}

#[cfg(test)]
mod tests {
    use super::*;

    struct EnvGuard(Option<std::ffi::OsString>);

    impl EnvGuard {
        fn set(value: &str) -> Self {
            let saved = std::env::var_os("CLAUDE_CONFIG_DIR");
            std::env::set_var("CLAUDE_CONFIG_DIR", value);
            Self(saved)
        }
    }

    impl Drop for EnvGuard {
        fn drop(&mut self) {
            match &self.0 {
                Some(v) => std::env::set_var("CLAUDE_CONFIG_DIR", v),
                None => std::env::remove_var("CLAUDE_CONFIG_DIR"),
            }
        }
    }

    #[test]
    fn paths_respect_claude_config_dir() {
        let dir = std::env::temp_dir().join(format!("cc-cfg-{}", std::process::id()));
        let _guard = EnvGuard::set(dir.to_str().unwrap());
        assert_eq!(config_dir(), dir);
        assert_eq!(config_path(), dir.join("settings.json"));
    }

    #[test]
    fn env_fragment_sets_all_aliases() {
        let env = env_fragment("http://127.0.0.1:8787/", "my-model", Some(64_000));
        assert_eq!(env["ANTHROPIC_BASE_URL"], json!("http://127.0.0.1:8787"));
        assert_eq!(env["ANTHROPIC_AUTH_TOKEN"], json!(LOCAL_API_KEY));
        for k in [
            "ANTHROPIC_MODEL",
            "ANTHROPIC_SMALL_FAST_MODEL",
            "ANTHROPIC_DEFAULT_OPUS_MODEL",
            "ANTHROPIC_DEFAULT_SONNET_MODEL",
            "ANTHROPIC_DEFAULT_HAIKU_MODEL",
        ] {
            assert_eq!(env[k], json!("my-model"), "{k}");
        }
        assert_eq!(env["CLAUDE_CODE_AUTO_COMPACT_WINDOW"], json!("64000"));
        assert_eq!(env["CLAUDE_CODE_AUTO_MODE_SERVER"], json!("0"));
    }

    #[test]
    fn merge_preserves_existing_env_and_keys() {
        let existing = json!({
            "env": { "FOO": "bar", "ANTHROPIC_MODEL": "old" },
            "permissions": { "allow": ["Bash"] }
        });
        let frag = settings_fragment("http://x", "new-model", None);
        let merged = merge_settings(&existing, &frag);
        assert_eq!(merged["env"]["FOO"], json!("bar"));
        assert_eq!(merged["env"]["ANTHROPIC_MODEL"], json!("new-model"));
        assert_eq!(merged["env"]["ANTHROPIC_BASE_URL"], json!("http://x"));
        assert_eq!(merged["permissions"]["allow"][0], json!("Bash"));
    }
}

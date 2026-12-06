//! OpenCode integration — generates the provider entry in
//! `~/.config/opencode/opencode.json` and the credential in
//! `~/.local/share/opencode/auth.json`, mirroring freellmapi's
//! `setup-opencode` generator. The local proxy needs no real auth, so the
//! stored key is a fixed placeholder that satisfies the client.

use crate::types::ModelEntry;
use serde_json::{json, Map, Value};
use std::path::PathBuf;

/// Key written to OpenCode's auth.json. The local server ignores it; it only
/// needs to be non-empty so the provider is considered configured.
pub const LOCAL_API_KEY: &str = "claude-companion-local";

pub const PROVIDER_ID: &str = "claude-companion";

pub fn config_dir() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            dirs::home_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join(".config")
        })
        .join("opencode")
}

pub fn data_dir() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            dirs::home_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join(".local")
                .join("share")
        })
        .join("opencode")
}

pub fn config_path() -> PathBuf {
    config_dir().join("opencode.json")
}

pub fn auth_path() -> PathBuf {
    data_dir().join("auth.json")
}

/// Other OpenCode config files that could shadow our provider options —
/// a stale `apiKey`/`baseURL` under `provider.claude-companion.options` in any of
/// them wins over auth.json and breaks requests.
pub fn override_candidates() -> Vec<PathBuf> {
    let config_home = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            dirs::home_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join(".config")
        });
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    vec![
        config_home.join("opencode/opencode.jsonc"),
        config_home.join("opencode/config.json"),
        home.join("opencode.json"),
        home.join("opencode.jsonc"),
        home.join(".opencode/opencode.json"),
        home.join(".opencode/opencode.jsonc"),
    ]
}

/// Returns the subset of `override_candidates` whose JSON contains a
/// `provider.claude-companion.options` object with `apiKey` or `baseURL` set.
/// JSONC files that fail strict parsing are skipped (left untouched).
pub fn stale_overrides() -> Vec<PathBuf> {
    override_candidates()
        .into_iter()
        .filter(|p| {
            let Ok(text) = std::fs::read_to_string(p) else {
                return false;
            };
            let Ok(v) = serde_json::from_str::<Value>(&text) else {
                return false;
            };
            v.pointer("/provider/claude-companion/options")
                .and_then(|o| o.as_object())
                .map(|o| o.contains_key("apiKey") || o.contains_key("baseURL"))
                .unwrap_or(false)
        })
        .collect()
}

/// Build the provider `models` map OpenCode expects. `default_model` goes
/// first and becomes the top-level `model`.
pub fn models_map(models: &[ModelEntry], default_model: Option<&str>) -> Map<String, Value> {
    let mut ordered: Vec<&ModelEntry> = Vec::new();
    if let Some(dm) = default_model {
        if let Some(m) = models.iter().find(|m| m.id == dm) {
            ordered.push(m);
        }
    }
    for m in models {
        if !ordered.iter().any(|o| o.id == m.id) {
            ordered.push(m);
        }
    }
    let mut map = Map::new();
    for m in ordered {
        let context = m.context_length.unwrap_or(128_000);
        map.insert(
            m.id.clone(),
            json!({
                "name": m.owned_by.clone().unwrap_or_else(|| m.id.clone()),
                "limit": { "context": context, "output": 8192 },
            }),
        );
    }
    map
}

/// The full `opencode.json` provider fragment to merge into the user's
/// config. Merge semantics: we preserve existing top-level keys.
pub fn provider_fragment(
    base_url: &str,
    models: &[ModelEntry],
    default_model: Option<&str>,
) -> Value {
    let mut fragment = json!({
        "provider": {
            PROVIDER_ID: {
                "npm": "@ai-sdk/openai-compatible",
                "name": "claude-companion",
                "options": {
                    "baseURL": format!("{}/v1", base_url.trim_end_matches('/')),
                },
                "models": Value::Object(models_map(models, default_model)),
            }
        }
    });
    // OpenCode only switches default when the top-level `model` names our
    // provider — a provider entry alone leaves the previous default in place.
    if let Some(dm) = default_model {
        fragment["model"] = json!(format!("{PROVIDER_ID}/{dm}"));
    }
    fragment
}

/// Deep-merge `fragment` into an existing config JSON value.
pub fn merge_config(existing: &Value, fragment: &Value) -> Value {
    let mut base = existing.clone();
    if let (Some(b), Some(f)) = (base.as_object_mut(), fragment.as_object()) {
        for (k, v) in f {
            if k == "provider" {
                // Merge provider.<id> rather than replace the whole map.
                let providers = b.entry("provider".to_string()).or_insert_with(|| json!({}));
                if let (Some(pb), Some(pf)) = (providers.as_object_mut(), v.as_object()) {
                    for (pid, pv) in pf {
                        pb.insert(pid.clone(), pv.clone());
                    }
                }
            } else {
                b.insert(k.clone(), v.clone());
            }
        }
    }
    base
}

/// auth.json entry for the provider.
pub fn auth_fragment() -> Value {
    json!({ PROVIDER_ID: { "type": "api", "key": LOCAL_API_KEY } })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Restore env vars on drop so a failed assert can't leak state into
    /// other tests running in the same process.
    struct EnvGuard {
        saved: Vec<(&'static str, Option<String>)>,
    }

    impl EnvGuard {
        fn set(vars: &[(&'static str, &str)]) -> Self {
            let saved = vars
                .iter()
                .map(|(k, _)| (*k, std::env::var(k).ok()))
                .collect();
            for (k, v) in vars {
                std::env::set_var(k, v);
            }
            Self { saved }
        }
    }

    impl Drop for EnvGuard {
        fn drop(&mut self) {
            for (k, v) in &self.saved {
                match v {
                    Some(val) => std::env::set_var(k, val),
                    None => std::env::remove_var(k),
                }
            }
        }
    }

    #[test]
    fn paths_respect_xdg_and_home() {
        let dir = std::env::temp_dir().join(format!("ft-oc-{}", std::process::id()));
        let cfg = dir.join("cfg");
        let data = dir.join("data");
        let home = dir.join("home");
        std::fs::create_dir_all(&home).unwrap();

        let _guard = EnvGuard::set(&[
            ("XDG_CONFIG_HOME", cfg.to_str().unwrap()),
            ("XDG_DATA_HOME", data.to_str().unwrap()),
            ("HOME", home.to_str().unwrap()),
        ]);

        assert_eq!(config_dir(), cfg.join("opencode"));
        assert_eq!(data_dir(), data.join("opencode"));
        assert_eq!(config_path(), cfg.join("opencode/opencode.json"));
        assert_eq!(auth_path(), data.join("opencode/auth.json"));

        // Six override candidates across config + home locations.
        let cands = override_candidates();
        assert_eq!(cands.len(), 6);
        assert!(cands.iter().any(|p| p.ends_with("opencode/opencode.jsonc")));
        assert!(cands.iter().any(|p| p.ends_with("opencode.json")));
        assert!(cands
            .iter()
            .any(|p| p.ends_with(".opencode/opencode.jsonc")));

        // No files yet -> no stale overrides.
        assert!(stale_overrides().is_empty());

        // A stale apiKey/baseURL in a candidate file is detected; other
        // options and clean files are ignored.
        std::fs::write(
            home.join("opencode.json"),
            r#"{"provider":{"claude-companion":{"options":{"apiKey":"x","baseURL":"http://old"}}}}"#,
        )
        .unwrap();
        std::fs::create_dir_all(cfg.join("opencode")).unwrap();
        std::fs::write(
            cfg.join("opencode/config.json"),
            r#"{"provider":{"claude-companion":{"options":{"other":1}}}}"#,
        )
        .unwrap();
        let stale = stale_overrides();
        assert_eq!(stale.len(), 1);
        assert!(stale[0].ends_with("opencode.json"));

        let _ = std::fs::remove_dir_all(&dir);
    }
}

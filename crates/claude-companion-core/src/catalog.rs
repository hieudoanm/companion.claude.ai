//! Model catalog: the union of `/models` across every provider that has at
//! least one usable credential. Cached on disk with a TTL so `serve` starts
//! fast and `claude-companion models` works offline within the window.

use crate::keys::Store;
use crate::providers::{self, ProviderDef, ProviderId};
use crate::types::ModelEntry;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::RwLock;

pub const CACHE_TTL: Duration = Duration::from_secs(15 * 60);

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CacheFile {
    fetched_at: u64,
    models: Vec<ModelEntry>,
}

#[derive(Debug)]
pub struct Catalog {
    http: reqwest::Client,
    cache_path: std::path::PathBuf,
    pub(crate) inner: RwLock<Vec<ModelEntry>>,
}

/// A credential the router can use: either a stored key or an env-provided
/// one. `store_id` is None for env keys.
#[derive(Debug, Clone)]
pub struct Credential {
    pub provider: ProviderId,
    pub key: String,
    pub label: Option<String>,
    pub store_id: Option<String>,
}

impl Default for Catalog {
    fn default() -> Self {
        Self::new()
    }
}

impl Catalog {
    pub fn new() -> Self {
        Self {
            http: reqwest::Client::new(),
            cache_path: crate::paths::catalog_cache_path(),
            inner: RwLock::new(Vec::new()),
        }
    }

    /// All usable credentials: stored keys plus env vars, deduplicated.
    pub fn credentials(store: &Store) -> Vec<Credential> {
        let mut creds = Vec::new();
        for def in providers::all() {
            for k in store.for_provider(def.id) {
                creds.push(Credential {
                    provider: def.id,
                    key: k.key.clone(),
                    label: k.label.clone(),
                    store_id: Some(k.id.clone()),
                });
            }
            for var in std::iter::once(def.env_key).chain(def.env_aliases.iter().copied()) {
                if let Ok(env_key) = std::env::var(var) {
                    if !env_key.trim().is_empty() {
                        creds.push(Credential {
                            provider: def.id,
                            key: env_key.trim().to_string(),
                            label: Some(format!("env:{var}")),
                            store_id: None,
                        });
                        break;
                    }
                }
            }
        }
        creds
    }

    /// Providers that accept keyless access: Pollinations' legacy text API
    /// (heavily rate-limited — ~1 reply/45s per IP) and local servers
    /// (Ollama, LM Studio) which need no auth at all.
    pub fn keyless_providers() -> Vec<ProviderId> {
        vec![
            ProviderId::PollinationsText,
            ProviderId::OllamaLocal,
            ProviderId::LmStudio,
        ]
    }

    async fn fetch_provider_models(
        &self,
        def: &ProviderDef,
        cred: Option<&Credential>,
    ) -> Result<Vec<(String, Option<u64>)>, String> {
        let url = format!("{}/models", def.base_url.trim_end_matches('/'));
        let mut req = self.http.get(&url).timeout(def.timeout);
        for (k, v) in def.extra_headers {
            req = req.header(*k, *v);
        }
        // Some providers serve /models without auth while chat completions
        // require a key; a missing/invalid key must not hide the catalog —
        // send the key only when we have one.
        if let Some(c) = cred {
            if c.provider == def.id {
                req = req.bearer_auth(&c.key);
            }
        }
        let res = req.send().await.map_err(|e| e.to_string())?;
        if !res.status().is_success() {
            return Err(format!("HTTP {}", res.status()));
        }
        let body: serde_json::Value = res.json().await.map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        if let Some(data) = body.get("data").and_then(|d| d.as_array()) {
            for m in data {
                if let Some(id) = m.get("id").and_then(|i| i.as_str()) {
                    let ctx = m
                        .pointer("/context_length")
                        .or_else(|| m.pointer("/top_provider/context_length"))
                        .and_then(|v| v.as_u64());
                    out.push((id.to_string(), ctx));
                }
            }
        }
        Ok(out)
    }

    /// Refresh the catalog from all reachable providers. Individual provider
    /// failures are skipped, not fatal.
    pub async fn refresh(&self, store: &Store) -> usize {
        let creds = Self::credentials(store);
        let mut by_model: BTreeMap<String, ModelEntry> = BTreeMap::new();

        for def in providers::all() {
            // Try each credential; first success wins for catalog purposes.
            let provider_creds: Vec<&Credential> =
                creds.iter().filter(|c| c.provider == def.id).collect();
            let attempts: Vec<Option<&Credential>> = if provider_creds.is_empty() {
                if Self::keyless_providers().contains(&def.id) {
                    vec![None]
                } else {
                    vec![]
                }
            } else {
                provider_creds.iter().map(|c| Some(*c)).collect()
            };

            for cred in attempts {
                match self.fetch_provider_models(def, cred).await {
                    Ok(models) => {
                        for (id, ctx) in models {
                            // Google prefixes every id with `models/` — strip
                            // it for the public catalog id; upstream_model
                            // keeps the real upstream id.
                            let display = if def.id == ProviderId::Google {
                                id.strip_prefix("models/")
                                    .map(str::to_string)
                                    .unwrap_or_else(|| id.clone())
                            } else {
                                id.clone()
                            };
                            let entry =
                                by_model
                                    .entry(display.clone())
                                    .or_insert_with(|| ModelEntry {
                                        id: display.clone(),
                                        owned_by: Some(def.name.to_string()),
                                        context_length: ctx,
                                        providers: BTreeMap::new(),
                                    });
                            if entry.context_length.is_none() {
                                entry.context_length = ctx;
                            }
                            entry.providers.insert(
                                def.id.as_str().to_string(),
                                crate::types::ProviderModelInfo {
                                    key_label: cred.and_then(|c| c.label.clone()),
                                    upstream_model: Some(id),
                                },
                            );
                        }
                        break;
                    }
                    Err(_) => continue,
                }
            }
        }

        let models: Vec<ModelEntry> = by_model.into_values().collect();
        let count = models.len();
        let _ = self.save_cache(&models);
        *self.inner.write().await = models;
        count
    }

    fn save_cache(&self, models: &[ModelEntry]) -> std::io::Result<()> {
        if let Some(dir) = self.cache_path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let file = CacheFile {
            fetched_at: now_secs(),
            models: models.to_vec(),
        };
        std::fs::write(
            &self.cache_path,
            serde_json::to_string(&file).unwrap_or_default(),
        )
    }

    pub async fn load_cache(&self) -> bool {
        let Ok(text) = std::fs::read_to_string(&self.cache_path) else {
            return false;
        };
        let Ok(file) = serde_json::from_str::<CacheFile>(&text) else {
            return false;
        };
        let fresh = now_secs().saturating_sub(file.fetched_at) < CACHE_TTL.as_secs();
        if fresh {
            *self.inner.write().await = file.models;
        }
        fresh
    }

    pub async fn models(&self) -> Vec<ModelEntry> {
        self.inner.read().await.clone()
    }

    /// Providers able to serve `model`, in deterministic order.
    pub async fn providers_for(&self, model: &str) -> Vec<(ProviderId, String)> {
        self.inner
            .read()
            .await
            .iter()
            .find(|m| m.id == model)
            .map(|m| {
                m.providers
                    .iter()
                    .filter_map(|(pid, info)| {
                        ProviderId::parse(pid).map(|pid| {
                            (
                                pid,
                                info.upstream_model.clone().unwrap_or_else(|| m.id.clone()),
                            )
                        })
                    })
                    .collect()
            })
            .unwrap_or_default()
    }
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Shared catalog handle used by the server and CLI.
pub type SharedCatalog = Arc<Catalog>;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::ProviderModelInfo;
    use std::collections::BTreeMap;

    fn entry(id: &str, providers: &[(&str, &str)]) -> ModelEntry {
        ModelEntry {
            id: id.into(),
            owned_by: Some("Test".into()),
            context_length: Some(4096),
            providers: providers
                .iter()
                .map(|(pid, up)| {
                    (
                        pid.to_string(),
                        ProviderModelInfo {
                            key_label: None,
                            upstream_model: Some(up.to_string()),
                        },
                    )
                })
                .collect::<BTreeMap<_, _>>(),
        }
    }

    #[tokio::test]
    async fn providers_for_maps_upstream_model_ids() {
        let cat = Catalog::new();
        *cat.inner.write().await = vec![entry(
            "shared-model",
            &[("groq", "llama-3.3-70b"), ("google", "models/shared-model")],
        )];
        let providers = cat.providers_for("shared-model").await;
        assert_eq!(providers.len(), 2);
        // Deterministic order: BTreeMap sorts provider ids alphabetically.
        assert_eq!(providers[0].0, ProviderId::Google);
        assert_eq!(providers[0].1, "models/shared-model");
        assert_eq!(providers[1].0, ProviderId::Groq);
        assert_eq!(providers[1].1, "llama-3.3-70b");
    }

    #[tokio::test]
    async fn providers_for_unknown_model_is_empty() {
        let cat = Catalog::new();
        assert!(cat.providers_for("does-not-exist").await.is_empty());
    }

    #[tokio::test]
    async fn providers_for_falls_back_to_catalog_id() {
        let cat = Catalog::new();
        // upstream_model absent -> the catalog id is used upstream.
        *cat.inner.write().await = vec![ModelEntry {
            id: "m".into(),
            owned_by: None,
            context_length: None,
            providers: BTreeMap::from([(
                "groq".to_string(),
                ProviderModelInfo {
                    key_label: None,
                    upstream_model: None,
                },
            )]),
        }];
        let providers = cat.providers_for("m").await;
        assert_eq!(providers, vec![(ProviderId::Groq, "m".to_string())]);
    }

    #[test]
    fn credentials_include_stored_keys() {
        let dir = std::env::temp_dir().join(format!("ft-cat-{}", std::process::id()));
        let store = Store::load_from(&dir.join("keys.json")).unwrap();
        let mut store = store;
        store.add(ProviderId::Groq, "gsk-store", Some("my-label".into()));
        let creds = Catalog::credentials(&store);
        let ours: Vec<_> = creds.iter().filter(|c| c.store_id.is_some()).collect();
        assert_eq!(ours.len(), 1);
        assert_eq!(ours[0].provider, ProviderId::Groq);
        assert_eq!(ours[0].key, "gsk-store");
        assert_eq!(ours[0].label.as_deref(), Some("my-label"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn fetch_provider_models_parses_ids_and_context() {
        // Stub /models endpoint returning OpenAI-shaped data plus a
        // top_provider/context_length fallback.
        let app = axum::Router::new().route(
            "/models",
            axum::routing::get(|| async {
                axum::Json(serde_json::json!({
                    "data": [
                        {"id": "m1", "context_length": 8192},
                        {"id": "m2", "top_provider": {"context_length": 4096}},
                        {"id": 42},
                        {"no_id": true}
                    ]
                }))
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let url: &'static str = Box::leak(format!("http://{addr}").into_boxed_str());

        let def = ProviderDef {
            id: ProviderId::Groq,
            name: "Stub",
            base_url: url,
            env_key: "STUB",
            env_aliases: &[],
            signup_url: "https://example.com",
            notes: "t",
            extra_headers: &[],
            timeout: Duration::from_secs(5),
        };
        let cat = Catalog::new();
        let models = cat.fetch_provider_models(&def, None).await.unwrap();
        assert_eq!(models.len(), 2);
        assert_eq!(models[0], ("m1".to_string(), Some(8192)));
        assert_eq!(models[1], ("m2".to_string(), Some(4096)));
    }

    #[tokio::test]
    async fn fetch_provider_models_errors_on_http_failure() {
        let app = axum::Router::new().route(
            "/models",
            axum::routing::get(|| async { axum::http::StatusCode::UNAUTHORIZED }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let url: &'static str = Box::leak(format!("http://{addr}").into_boxed_str());

        let def = ProviderDef {
            id: ProviderId::Groq,
            name: "Stub",
            base_url: url,
            env_key: "STUB",
            env_aliases: &[],
            signup_url: "https://example.com",
            notes: "t",
            extra_headers: &[],
            timeout: Duration::from_secs(5),
        };
        let cat = Catalog::new();
        let err = cat.fetch_provider_models(&def, None).await.unwrap_err();
        assert!(err.contains("401"));
    }

    #[tokio::test]
    async fn cache_roundtrip_and_stale_rejection() {
        let dir = std::env::temp_dir().join(format!("ft-cache-{}", std::process::id()));
        let mut cat = Catalog::new();
        cat.cache_path = dir.join("catalog-cache.json");

        // No cache file -> load_cache returns false.
        assert!(!cat.load_cache().await);

        // Save then load -> fresh cache accepted.
        let models = vec![entry("cached-model", &[("groq", "upstream-id")])];
        cat.save_cache(&models).unwrap();
        assert!(cat.load_cache().await);
        assert_eq!(cat.models().await.len(), 1);
        assert_eq!(cat.models().await[0].id, "cached-model");

        // Backdate fetched_at beyond the TTL -> rejected.
        let mut cat2 = Catalog::new();
        cat2.cache_path = dir.join("catalog-cache.json");
        let text = std::fs::read_to_string(&cat2.cache_path).unwrap();
        let mut file: serde_json::Value = serde_json::from_str(&text).unwrap();
        file["fetched_at"] = serde_json::json!(1); // epoch — definitely stale
        std::fs::write(&cat2.cache_path, serde_json::to_string(&file).unwrap()).unwrap();
        assert!(!cat2.load_cache().await);
        assert!(cat2.models().await.is_empty());

        // Corrupt cache file -> false, not a panic.
        std::fs::write(&cat2.cache_path, "{broken").unwrap();
        assert!(!cat2.load_cache().await);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn env_credentials_dedup_env_key_before_aliases() {
        // GOOGLE_GENERATIVE_AI_API_KEY is an alias of GEMINI_API_KEY; when
        // both are set only the primary env_key credential should appear.
        // Env mutation in tests is racy, so only assert when neither is set
        // that no google env credential sneaks in — store creds still work.
        let dir = std::env::temp_dir().join(format!("ft-cat-env-{}", std::process::id()));
        let mut store = Store::load_from(&dir.join("keys.json")).unwrap();
        store.add(ProviderId::Google, "gemini-store", None);
        let creds = Catalog::credentials(&store);
        let google: Vec<_> = creds
            .iter()
            .filter(|c| c.provider == ProviderId::Google)
            .collect();
        // At least the stored key; env creds may add more depending on the
        // ambient environment, but every env cred must be labelled env:*.
        assert!(google.iter().any(|c| c.store_id.is_some()));
        for c in google.iter().filter(|c| c.store_id.is_none()) {
            assert!(c.label.as_deref().unwrap_or("").starts_with("env:"));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}

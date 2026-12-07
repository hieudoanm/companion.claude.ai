//! Static registry of free-tier LLM providers. Modeled on freellmapi's
//! provider adapters: every entry here speaks the OpenAI Chat Completions
//! wire format, so one HTTP path covers the whole catalog.
//!
//! To add a provider: append a `ProviderDef` to `REGISTRY`. Entries whose
//! upstream needs a non-OpenAI dialect (e.g. Gemini's generateContent) need a
//! dedicated adapter — do not fake it with this registry.

use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProviderId {
    Google,
    Groq,
    Cerebras,
    Nvidia,
    Mistral,
    // Serde names match as_str(); aliases keep keys.json files written by
    // older versions (plain kebab-case variant names) loadable.
    #[serde(rename = "openrouter", alias = "open-router")]
    OpenRouter,
    Pollinations,
    /// Legacy keyless text API (`text.pollinations.ai/openai`) — separate
    /// from `Pollinations` (the keyed `gen.pollinations.ai` gateway).
    PollinationsText,
    Llmtr,
    #[serde(rename = "huggingface", alias = "hugging-face")]
    HuggingFace,
    Zhipu,
    Siliconflow,
    Routeway,
    OllamaCloud,
    /// Local Ollama server (`ollama serve`) — OpenAI-compatible, keyless.
    OllamaLocal,
    /// LM Studio local server — OpenAI-compatible, keyless.
    LmStudio,
    #[serde(rename = "reka", alias = "re-art")]
    ReArt,
}

impl ProviderId {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Google => "google",
            Self::Groq => "groq",
            Self::Cerebras => "cerebras",
            Self::Nvidia => "nvidia",
            Self::Mistral => "mistral",
            Self::OpenRouter => "openrouter",
            Self::Pollinations => "pollinations",
            Self::PollinationsText => "pollinations-text",
            Self::Llmtr => "llmtr",
            Self::HuggingFace => "huggingface",
            Self::Zhipu => "zhipu",
            Self::Siliconflow => "siliconflow",
            Self::Routeway => "routeway",
            Self::OllamaCloud => "ollama-cloud",
            Self::OllamaLocal => "ollama-local",
            Self::LmStudio => "lm-studio",
            Self::ReArt => "reka",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        REGISTRY.iter().find(|p| p.id.as_str() == s).map(|p| p.id)
    }
}

#[derive(Debug, Clone)]
pub struct ProviderDef {
    pub id: ProviderId,
    pub name: &'static str,
    /// OpenAI-compatible base URL; `/chat/completions` and `/models` are
    /// appended by the client.
    pub base_url: &'static str,
    /// Env var the CLI checks for a pre-provisioned key.
    pub env_key: &'static str,
    /// Alternative env vars also accepted (first match wins, env_key first).
    pub env_aliases: &'static [&'static str],
    /// Where the user gets a free key.
    pub signup_url: &'static str,
    /// Free-tier notes shown by `claude-companion providers`.
    pub notes: &'static str,
    /// Extra static headers some providers require (e.g. browser UA to pass
    /// Cloudflare in front of the API).
    pub extra_headers: &'static [(&'static str, &'static str)],
    pub timeout: Duration,
}

const fn def(
    id: ProviderId,
    name: &'static str,
    base_url: &'static str,
    env_key: &'static str,
    signup_url: &'static str,
    notes: &'static str,
) -> ProviderDef {
    ProviderDef {
        id,
        name,
        base_url,
        env_key,
        env_aliases: &[],
        signup_url,
        notes,
        extra_headers: &[],
        timeout: Duration::from_secs(120),
    }
}

pub const REGISTRY: &[ProviderDef] = &[
    ProviderDef {
        env_aliases: &["GOOGLE_API_KEY", "GOOGLE_GENERATIVE_AI_API_KEY"],
        ..def(
            ProviderId::Google,
            "Google AI Studio",
            "https://generativelanguage.googleapis.com/v1beta/openai",
            "GEMINI_API_KEY",
            "https://aistudio.google.com/apikey",
            "Gemini free tier via the OpenAI-compatible endpoint; daily caps.",
        )
    },
    def(
        ProviderId::Groq,
        "Groq",
        "https://api.groq.com/openai/v1",
        "GROQ_API_KEY",
        "https://console.groq.com/keys",
        "Free tier with daily token limits; fast LPU inference.",
    ),
    def(
        ProviderId::Cerebras,
        "Cerebras",
        "https://api.cerebras.ai/v1",
        "CEREBRAS_API_KEY",
        "https://cloud.cerebras.ai/",
        "Free tier on the fastest inference hardware; daily request caps.",
    ),
    def(
        ProviderId::Nvidia,
        "NVIDIA NIM",
        "https://integrate.api.nvidia.com/v1",
        "NVIDIA_API_KEY",
        "https://build.nvidia.com/",
        "Free API catalog (Nemotron, Llama, Mistral, DeepSeek variants).",
    ),
    def(
        ProviderId::Mistral,
        "Mistral",
        "https://api.mistral.ai/v1",
        "MISTRAL_API_KEY",
        "https://console.mistral.ai/",
        "La Plateforme free tier requires opting into data training.",
    ),
    ProviderDef {
        env_aliases: &["OPEN_ROUTER_API_KEY"],
        ..def(
            ProviderId::OpenRouter,
            "OpenRouter",
            "https://openrouter.ai/api/v1",
            "OPENROUTER_API_KEY",
            "https://openrouter.ai/keys",
            "One key, many models; filter for ':free' model ids.",
        )
    },
    def(
        ProviderId::Pollinations,
        "Pollinations",
        "https://gen.pollinations.ai/v1",
        "POLLINATIONS_API_KEY",
        "https://pollinations.ai/",
        "Requires an API key (pollinations.ai); the old seed tier now 401s.",
    ),
    def(
        ProviderId::PollinationsText,
        "Pollinations Text (keyless)",
        "https://text.pollinations.ai/openai",
        "POLLINATIONS_TEXT_API_KEY",
        "https://pollinations.ai/",
        "Keyless classic API — ~1 reply/45s per IP; last-resort fallback only.",
    ),
    def(
        ProviderId::Llmtr,
        "LLMTR",
        "https://llmtr.com/v1",
        "LLMTR_API_KEY",
        "https://llmtr.com/",
        "Free OpenAI-compatible gateway; key from the dashboard.",
    ),
    def(
        ProviderId::HuggingFace,
        "Hugging Face",
        "https://router.huggingface.co/v1",
        "HF_TOKEN",
        "https://huggingface.co/settings/tokens",
        "Inference Providers router; recurring free monthly credit.",
    ),
    def(
        ProviderId::Zhipu,
        "Zhipu (Z.ai)",
        "https://open.bigmodel.cn/api/paas/v4",
        "ZHIPU_API_KEY",
        "https://open.bigmodel.cn/",
        "GLM coding-plan free quota; OpenAI-compatible v4 endpoint.",
    ),
    def(
        ProviderId::Siliconflow,
        "SiliconFlow",
        "https://api.siliconflow.com/v1",
        "SILICONFLOW_API_KEY",
        "https://cloud.siliconflow.cn/",
        "Free small models (Qwen, GLM); OpenAI-compatible.",
    ),
    ProviderDef {
        extra_headers: &[("User-Agent", "Mozilla/5.0 claude-companion/0.0.1")],
        ..def(
            ProviderId::Routeway,
            "Routeway",
            "https://api.routeway.ai/v1",
            "ROUTEWAY_API_KEY",
            "https://routeway.ai/",
            "Free ':free'-suffixed models; Cloudflare requires a browser UA.",
        )
    },
    def(
        ProviderId::OllamaCloud,
        "Ollama Cloud",
        "https://ollama.com/v1",
        "OLLAMA_API_KEY",
        "https://ollama.com/settings/keys",
        "Free plan: session caps and GPU-time quota; some models need a plan.",
    ),
    def(
        ProviderId::OllamaLocal,
        "Ollama (local)",
        "http://localhost:11434/v1",
        "OLLAMA_LOCAL_API_KEY",
        "https://ollama.com/",
        "Keyless local server — `ollama serve` + `ollama pull <model>`; models appear in the catalog while it runs.",
    ),
    def(
        ProviderId::LmStudio,
        "LM Studio (local)",
        "http://localhost:1234/v1",
        "LM_API_TOKEN",
        "https://lmstudio.ai/",
        "Keyless local server — start the model in LM Studio's Local Server tab.",
    ),
    def(
        ProviderId::ReArt,
        "Reka",
        "https://api.reka.ai/v1",
        "REKA_API_KEY",
        "https://platform.reka.ai/",
        "Free API credits on signup; OpenAI-compatible chat.",
    ),
];

pub fn get(id: ProviderId) -> &'static ProviderDef {
    REGISTRY
        .iter()
        .find(|p| p.id == id)
        .expect("registry entry")
}

pub fn all() -> &'static [ProviderDef] {
    REGISTRY
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_roundtrips_every_registry_id() {
        for def in all() {
            assert_eq!(ProviderId::parse(def.id.as_str()), Some(def.id));
        }
    }

    #[test]
    fn parse_rejects_unknown_and_case_mismatch() {
        assert_eq!(ProviderId::parse("not-a-provider"), None);
        assert_eq!(ProviderId::parse("GROQ"), None);
        assert_eq!(ProviderId::parse(""), None);
    }

    #[test]
    fn serde_names_match_as_str() {
        // Serde ids are the canonical as_str() ids used by the catalog,
        // router bench keys, and usage records.
        for def in all() {
            let s = serde_json::to_string(&def.id).unwrap();
            assert_eq!(s, format!("\"{}\"", def.id.as_str()));
            let back: ProviderId = serde_json::from_str(&s).unwrap();
            assert_eq!(back, def.id);
        }
    }

    #[test]
    fn serde_aliases_accept_legacy_kebab_names() {
        // keys.json files written before the rename used plain kebab-case
        // variant names — they must still load.
        for (legacy, id) in [
            ("open-router", ProviderId::OpenRouter),
            ("hugging-face", ProviderId::HuggingFace),
            ("re-art", ProviderId::ReArt),
        ] {
            let parsed: ProviderId = serde_json::from_str(&format!("\"{legacy}\"")).unwrap();
            assert_eq!(parsed, id);
        }
    }

    #[test]
    fn get_returns_matching_def() {
        for id in [
            ProviderId::Google,
            ProviderId::Groq,
            ProviderId::Pollinations,
            ProviderId::ReArt,
        ] {
            assert_eq!(get(id).id, id);
        }
    }

    #[test]
    fn registry_entries_have_required_fields() {
        for def in all() {
            assert!(!def.name.is_empty());
            assert!(!def.signup_url.is_empty());
            assert!(!def.notes.is_empty());
            assert!(def.timeout.as_secs() > 0);
            // env_key must not collide with an alias.
            assert!(!def.env_aliases.contains(&def.env_key));
        }
    }

    #[test]
    fn keyless_and_header_exceptions_are_explicit() {
        // Keyless providers: Pollinations legacy text + local servers.
        assert_eq!(
            crate::catalog::Catalog::keyless_providers(),
            vec![
                ProviderId::PollinationsText,
                ProviderId::OllamaLocal,
                ProviderId::LmStudio,
            ]
        );
        // Routeway is the only provider needing a browser UA.
        let with_ua: Vec<_> = all()
            .iter()
            .filter(|d| !d.extra_headers.is_empty())
            .map(|d| d.id)
            .collect();
        assert_eq!(with_ua, vec![ProviderId::Routeway]);
    }
}

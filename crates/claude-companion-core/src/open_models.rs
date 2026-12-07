//! Static list of free open-weight models runnable locally (Ollama tags),
//! embedded in the binary so `models --local` and `system` work offline.
//! RAM figures assume a Q4-class quant plus KV-cache headroom.

use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;

#[derive(Debug, Clone, Deserialize)]
pub struct OpenModel {
    /// Ollama-style tag, e.g. `qwen3:8b`.
    pub id: String,
    pub name: String,
    /// Parameters in billions (rounded).
    pub params_b: u32,
    /// Minimum total system RAM in GiB for a usable Q4 run.
    pub min_ram_gb: u32,
    pub context: u32,
}

static MODELS: OnceLock<Vec<OpenModel>> = OnceLock::new();
static BENCH: OnceLock<BTreeMap<String, f64>> = OnceLock::new();

/// SWE-bench Verified % resolved per Ollama tag (best harness result).
/// Generated from packages/data/open-models-benchmark.csv.
fn bench() -> &'static BTreeMap<String, f64> {
    BENCH.get_or_init(|| {
        serde_json::from_str(include_str!("open_models_bench.json")).unwrap_or_default()
    })
}

pub fn all() -> &'static [OpenModel] {
    MODELS.get_or_init(|| {
        let mut v: Vec<OpenModel> =
            serde_json::from_str(include_str!("open_models.json")).unwrap_or_default();
        v.sort_by_key(|m| m.min_ram_gb);
        v
    })
}

impl OpenModel {
    /// Fits if the model's RAM floor stays under ~75% of total RAM, leaving
    /// room for the OS and the KV cache.
    pub fn fits(&self, total_ram_gb: u64) -> bool {
        u64::from(self.min_ram_gb) * 4 <= total_ram_gb * 3
    }

    /// SWE-bench Verified score, 0.0 when the model has no published run.
    pub fn bench_score(&self) -> f64 {
        bench().get(&self.id).copied().unwrap_or(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_list_parses_and_is_sorted() {
        let models = all();
        assert!(models.len() >= 20);
        assert!(models
            .windows(2)
            .all(|w| w[0].min_ram_gb <= w[1].min_ram_gb));
        assert!(models.iter().all(|m| !m.id.is_empty() && m.context > 0));
    }

    #[test]
    fn fits_respects_ram_headroom() {
        // Largest model in the list (100B+-class) — far beyond any
        // realistic desktop, so it must not fit 16 GiB but fit a big box.
        let m = all().iter().max_by_key(|m| m.params_b).unwrap();
        assert!(m.params_b >= 70);
        assert!(m.fits(1024));
        assert!(!m.fits(16));
    }
}

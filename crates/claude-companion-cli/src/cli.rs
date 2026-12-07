use anyhow::{bail, Context, Result};
use clap::{Args, Subcommand};
use claude_companion_core::{
    agents::{claude_code, codex, open_code as opencode},
    keys::{KeyStoreError, Store},
    open_models, paths, providers,
    types::ModelEntry,
    usage,
};
use serde_json::{json, Value};
use std::path::Path;
use std::process::Command;

pub const DEFAULT_PORT: u16 = 8787;
pub const DEFAULT_HOST: &str = "127.0.0.1";

#[derive(Args)]
pub struct ServeArgs {
    /// Address to bind. Keep loopback — the proxy holds plaintext keys.
    #[arg(long, default_value = DEFAULT_HOST)]
    pub host: String,
    #[arg(long, default_value_t = DEFAULT_PORT)]
    pub port: u16,
    /// Refresh the model catalog before serving.
    #[arg(long)]
    pub refresh: bool,
}

impl Default for ServeArgs {
    fn default() -> Self {
        Self {
            host: DEFAULT_HOST.to_string(),
            port: DEFAULT_PORT,
            refresh: false,
        }
    }
}

#[derive(Args)]
pub struct KeysArgs {
    #[command(subcommand)]
    pub command: KeysCommand,
}

#[derive(Subcommand)]
pub enum KeysCommand {
    /// Add a key: `claude-companion keys add groq gsk_... [--label work]`
    Add {
        provider: String,
        key: String,
        #[arg(long)]
        label: Option<String>,
    },
    /// Import keys from provider env vars (GROQ_API_KEY, ...).
    ImportEnv,
    /// List stored keys (values are never printed).
    List,
    /// Remove a key by id (see `keys list`).
    Remove { id: String },
    /// Test a stored key against the provider's /models endpoint.
    Test { id: String },
}

#[derive(Args)]
pub struct ModelsArgs {
    /// Refresh from providers before listing.
    #[arg(long)]
    pub refresh: bool,
    /// Only list models for one provider.
    #[arg(long)]
    pub provider: Option<String>,
    /// List the built-in free open-weight models (local Ollama/LM Studio).
    #[arg(long)]
    pub local: bool,
}

#[derive(Args)]
pub struct UsageArgs {
    /// Emit the full summary as JSON.
    #[arg(long)]
    pub json: bool,
    /// Only show one provider's breakdown.
    #[arg(long)]
    pub provider: Option<String>,
}

#[derive(Args)]
pub struct QuotaArgs {
    #[command(subcommand)]
    pub command: QuotaCommand,
}

#[derive(Subcommand)]
pub enum QuotaCommand {
    /// List configured per-provider token caps.
    List,
    /// Set caps: `claude-companion quota set groq --daily-tokens 100000 --monthly-tokens 1000000 --rpm 30`
    Set {
        provider: String,
        #[arg(long)]
        daily_tokens: Option<u64>,
        #[arg(long)]
        monthly_tokens: Option<u64>,
        /// Local requests-per-minute cap (sliding 60s window).
        #[arg(long)]
        rpm: Option<u32>,
    },
    /// Remove a provider's caps.
    Remove { provider: String },
}

#[derive(Args)]
pub struct TuiArgs {
    /// Model id to start with (catalog default when omitted).
    #[arg(long)]
    pub model: Option<String>,
}

#[derive(Args)]
pub struct SetupArgs {
    /// Which agent to configure: `opencode`, `claude-code`, or `codex`.
    #[arg(long, default_value = "opencode")]
    pub agent: String,
    /// Base URL of the local proxy.
    #[arg(long, default_value = "http://127.0.0.1:8787")]
    pub url: String,
    /// Default model id (must exist in the catalog; first model otherwise).
    #[arg(long)]
    pub model: Option<String>,
    /// Write config without touching files (print to stdout).
    #[arg(long)]
    pub dry_run: bool,
}

pub async fn serve(args: ServeArgs) -> Result<()> {
    let state = crate::shared_state().await?;
    let store = state.store.read().await;
    tracing::info!("key store: {} key(s)", store.all().len());
    drop(store);

    if args.refresh {
        refresh_catalog(&state).await;
    } else {
        let catalog = state.catalog.clone();
        let loaded = catalog.load_cache().await;
        if loaded {
            tracing::info!("catalog cache loaded");
        } else {
            // First run (or stale cache): fetch the catalog so the proxy is
            // usable immediately — keyless providers need no credentials.
            tracing::info!("catalog cache empty/stale — refreshing");
            refresh_catalog(&state).await;
        }
    }

    let app = claude_companion_core::server::build_router(state);
    let listener = tokio::net::TcpListener::bind((args.host.as_str(), args.port)).await?;
    tracing::info!(
        "claude-companion listening on http://{}:{}/v1 (usage dashboard: /usage)",
        args.host,
        args.port
    );
    axum::serve(listener, app).await?;
    Ok(())
}

async fn refresh_catalog(state: &claude_companion_core::server::AppState) {
    let store = state.store.read().await;
    let n = state.catalog.refresh(&store).await;
    tracing::info!("catalog refreshed: {n} model(s)");
}

pub async fn keys(args: KeysArgs) -> Result<()> {
    paths::ensure_data_dir()?;
    match args.command {
        KeysCommand::Add {
            provider,
            key,
            label,
        } => {
            let pid = providers::ProviderId::parse(&provider).with_context(|| {
                format!("unknown provider '{provider}' — see `claude-companion providers`")
            })?;
            let mut store = Store::load()?;
            let rec = store.add(pid, key, label);
            store.save()?;
            println!("added {} (id: {})", pid.as_str(), rec.id);
        }
        KeysCommand::ImportEnv => {
            let mut store = Store::load()?;
            let mut added = 0;
            for def in providers::all() {
                for var in std::iter::once(def.env_key).chain(def.env_aliases.iter().copied()) {
                    if let Ok(v) = std::env::var(var) {
                        if !v.trim().is_empty() {
                            store.add(def.id, v.trim(), Some(format!("env:{var}")));
                            added += 1;
                            println!("imported {} from {}", def.id.as_str(), var);
                            break;
                        }
                    }
                }
            }
            if added == 0 {
                println!("no provider env vars set");
            }
            store.save()?;
        }
        KeysCommand::List => {
            let store = Store::load()?;
            if store.is_empty() {
                println!("no keys stored — `claude-companion keys add <provider> <key>`");
                return Ok(());
            }
            for k in store.all() {
                println!(
                    "{:<24} {:<14} {:<8} failures={} {}",
                    k.id,
                    k.provider.as_str(),
                    if k.enabled { "enabled" } else { "disabled" },
                    k.failures,
                    k.label.as_deref().unwrap_or("")
                );
            }
        }
        KeysCommand::Remove { id } => {
            let mut store = Store::load()?;
            match store.remove(&id) {
                Ok(k) => {
                    store.save()?;
                    println!("removed {} ({})", k.id, k.provider.as_str());
                }
                Err(KeyStoreError::NotFound(_)) => bail!("no key with id '{id}'"),
                Err(e) => return Err(e.into()),
            }
        }
        KeysCommand::Test { id } => {
            let store = Store::load()?;
            let key = store
                .all()
                .iter()
                .find(|k| k.id == id)
                .with_context(|| format!("no key with id '{id}'"))?;
            let def = providers::get(key.provider);
            let url = format!("{}/models", def.base_url.trim_end_matches('/'));
            let res = reqwest_get(&url, &key.key, def).await?;
            match res {
                Ok(status) if status.is_success() => {
                    println!("{}: OK (HTTP {})", id, status.as_u16());
                }
                Ok(status) => println!("{}: HTTP {} — key may be invalid", id, status.as_u16()),
                Err(e) => println!("{}: request failed: {e}", id),
            }
        }
    }
    Ok(())
}

async fn reqwest_get(
    url: &str,
    key: &str,
    def: &providers::ProviderDef,
) -> Result<reqwest::Result<reqwest::StatusCode>> {
    let client = reqwest::Client::new();
    let mut req = client.get(url).timeout(def.timeout);
    for (k, v) in def.extra_headers {
        req = req.header(*k, *v);
    }
    if !key.is_empty() {
        req = req.bearer_auth(key);
    }
    Ok(req.send().await.map(|r| r.status()))
}

pub async fn models(args: ModelsArgs) -> Result<()> {
    if args.local {
        print_open_models(open_models::all());
        println!(
            "\n{} open model(s) — run locally with `ollama run <id>`",
            open_models::all().len()
        );
        return Ok(());
    }
    paths::ensure_data_dir()?;
    let state = crate::shared_state().await?;
    let store = state.store.read().await;
    let catalog = state.catalog.clone();
    drop(store);

    let loaded = catalog.load_cache().await;
    if args.refresh || !loaded {
        let store = state.store.read().await;
        let n = catalog.refresh(&store).await;
        eprintln!("catalog: {n} model(s)");
    }

    let mut models = catalog.models().await;
    if let Some(pid) = &args.provider {
        let pid = providers::ProviderId::parse(pid)
            .with_context(|| format!("unknown provider '{pid}'"))?;
        models.retain(|m| m.providers.contains_key(pid.as_str()));
    }
    for m in &models {
        let provs: Vec<&str> = m.providers.keys().map(String::as_str).collect();
        println!(
            "{:<48} ctx={:<7} [{}]",
            m.id,
            m.context_length
                .map(|c| c.to_string())
                .unwrap_or_else(|| "-".into()),
            provs.join(", ")
        );
    }
    println!("\n{} model(s)", models.len());
    Ok(())
}

pub fn usage(args: UsageArgs) -> Result<()> {
    paths::ensure_data_dir()?;
    let summary = usage::summary();
    if args.json {
        println!("{}", serde_json::to_string_pretty(&summary)?);
        return Ok(());
    }
    if let Some(pid) = &args.provider {
        let pid = providers::ProviderId::parse(pid)
            .with_context(|| format!("unknown provider '{pid}'"))?
            .as_str()
            .to_string();
        let mut filtered = summary.clone();
        filtered.providers.retain(|p| p.provider == pid);
        if filtered.providers.is_empty() {
            println!("no usage recorded for '{pid}'");
            return Ok(());
        }
        print!("{}", usage::format_summary(&filtered));
        return Ok(());
    }
    print!("{}", usage::format_summary(&summary));
    Ok(())
}

pub fn quota(args: QuotaArgs) -> Result<()> {
    paths::ensure_config_dir()?;
    let mut quotas = usage::load_quotas();
    match args.command {
        QuotaCommand::List => {
            if quotas.is_empty() {
                println!(
                    "no quotas set — `claude-companion quota set <provider> --daily-tokens N --monthly-tokens N`"
                );
                return Ok(());
            }
            let summary = usage::summary();
            for (pid, q) in &quotas {
                let p = summary.providers.iter().find(|p| &p.provider == pid);
                println!("{pid}:");
                if let Some(c) = q.daily_tokens {
                    let used = p.map(|p| p.daily_tokens_used).unwrap_or(0);
                    println!(
                        "  daily:   {used} / {c} used ({} left)",
                        c.saturating_sub(used)
                    );
                }
                if let Some(c) = q.monthly_tokens {
                    let used = p.map(|p| p.monthly_tokens_used).unwrap_or(0);
                    println!(
                        "  monthly: {used} / {c} used ({} left)",
                        c.saturating_sub(used)
                    );
                }
                if let Some(rpm) = q.requests_per_minute {
                    println!("  rate:    {rpm} req/min (local cap)");
                }
            }
        }
        QuotaCommand::Set {
            provider,
            daily_tokens,
            monthly_tokens,
            rpm,
        } => {
            if daily_tokens.is_none() && monthly_tokens.is_none() && rpm.is_none() {
                bail!("pass --daily-tokens, --monthly-tokens, and/or --rpm");
            }
            let pid = providers::ProviderId::parse(&provider)
                .with_context(|| format!("unknown provider '{provider}'"))?
                .as_str()
                .to_string();
            let entry = quotas.entry(pid.clone()).or_default();
            if let Some(d) = daily_tokens {
                entry.daily_tokens = Some(d);
            }
            if let Some(m) = monthly_tokens {
                entry.monthly_tokens = Some(m);
            }
            if let Some(r) = rpm {
                entry.requests_per_minute = Some(r);
            }
            usage::save_quotas(&quotas)?;
            println!("quota set for {pid}");
        }
        QuotaCommand::Remove { provider } => {
            let pid = providers::ProviderId::parse(&provider)
                .with_context(|| format!("unknown provider '{provider}'"))?
                .as_str()
                .to_string();
            if quotas.remove(&pid).is_none() {
                bail!("no quota set for '{pid}'");
            }
            usage::save_quotas(&quotas)?;
            println!("quota removed for {pid}");
        }
    }
    Ok(())
}

/// RAM tiers for grouping the open-model list, in GiB.
const RAM_BUCKETS_GB: [u64; 8] = [4, 8, 16, 32, 64, 128, 256, 512];

fn ram_bucket(min_ram_gb: u64) -> usize {
    RAM_BUCKETS_GB
        .iter()
        .position(|&cap| min_ram_gb <= cap)
        .unwrap_or(RAM_BUCKETS_GB.len())
}

fn print_open_models(models: &[open_models::OpenModel]) {
    if models.is_empty() {
        return;
    }
    let id_w = models.iter().map(|m| m.id.len()).max().unwrap_or(0);
    let labels = RAM_BUCKETS_GB
        .iter()
        .map(|&cap| format!("under {cap} GiB"))
        .chain(std::iter::once("over 512 GiB".to_string()));
    for (b, label) in labels.enumerate() {
        let mut group: Vec<_> = models
            .iter()
            .filter(|m| ram_bucket(u64::from(m.min_ram_gb)) == b)
            .collect();
        // Rank by SWE-bench score; unscored models (0.0) sink to the bottom.
        // Stable sort keeps the min_ram/id order within equal scores.
        group.sort_by(|a, b| {
            b.bench_score()
                .partial_cmp(&a.bench_score())
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        if group.is_empty() {
            continue;
        }
        println!("\n{label}:");
        for m in group {
            let score = m.bench_score();
            let swe = if score > 0.0 {
                format!("{score:.1}")
            } else {
                "-".to_string()
            };
            println!(
                "  {:<id_w$} {:>3}B  needs {}GiB  ctx={:<7} swe={}",
                m.id,
                m.params_b,
                m.min_ram_gb,
                m.context,
                swe,
                id_w = id_w
            );
        }
    }
}

/// Total physical RAM in GiB, best-effort per OS.
fn total_ram_gb() -> Option<u64> {
    #[cfg(target_os = "macos")]
    {
        let out = Command::new("sysctl")
            .args(["-n", "hw.memsize"])
            .output()
            .ok()?;
        let bytes: u64 = String::from_utf8_lossy(&out.stdout).trim().parse().ok()?;
        return Some(bytes / (1024 * 1024 * 1024));
    }
    #[cfg(target_os = "linux")]
    {
        let text = std::fs::read_to_string("/proc/meminfo").ok()?;
        let kb: u64 = text
            .lines()
            .find_map(|l| l.strip_prefix("MemTotal:"))?
            .split_whitespace()
            .nth(1)?
            .parse()
            .ok()?;
        return Some(kb / (1024 * 1024));
    }
    #[cfg(target_os = "windows")]
    {
        let out = Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "(Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory",
            ])
            .output()
            .ok()?;
        let bytes: u64 = String::from_utf8_lossy(&out.stdout).trim().parse().ok()?;
        return Some(bytes / (1024 * 1024 * 1024));
    }
    #[allow(unreachable_code)]
    None
}

/// `claude-companion system` — hardware specs plus which built-in open
/// models fit in this machine's RAM.
pub fn system() -> Result<()> {
    let cores = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(0);
    let ram_gb = total_ram_gb();
    println!("system:");
    println!(
        "  os:   {} {}",
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    println!("  cpu:  {cores} logical core(s)");
    println!(
        "  ram:  {}",
        ram_gb
            .map(|g| format!("{g} GiB"))
            .unwrap_or_else(|| "unknown".into())
    );

    let models = open_models::all();
    match ram_gb {
        Some(gb) => {
            let fits: Vec<_> = models.iter().filter(|m| m.fits(gb)).cloned().collect();
            let skipped = models.len() - fits.len();
            println!(
                "\n{} of {} open model(s) fit in {gb} GiB RAM:",
                fits.len(),
                models.len()
            );
            print_open_models(&fits);
            if skipped > 0 {
                println!("\n{skipped} model(s) need more RAM — full list: `claude-companion models --local`");
            }
        }
        None => {
            println!("\nRAM unknown — full open model list: `claude-companion models --local`");
        }
    }
    println!("run locally with `ollama run <id>` — served through the ollama-local provider.");
    Ok(())
}

pub fn providers() -> Result<()> {
    for def in providers::all() {
        let env_var = std::iter::once(def.env_key)
            .chain(def.env_aliases.iter().copied())
            .find(|v| std::env::var(v).is_ok_and(|x| !x.trim().is_empty()));
        let env = env_var.map(|_| " (env set)").unwrap_or("");
        println!("{:<14} {}", def.id.as_str(), def.name);
        println!("  base:    {}", def.base_url);
        println!("  key:     {}{}", env_var.unwrap_or(def.env_key), env);
        println!("  signup:  {}", def.signup_url);
        println!("  notes:   {}", def.notes);
    }
    Ok(())
}

pub async fn setup(args: SetupArgs) -> Result<()> {
    match args.agent.as_str() {
        "opencode" | "open-code" | "claude-code" | "claude" | "codex" => {}
        other => bail!("unknown --agent '{other}' — expected opencode, claude-code, or codex"),
    }
    paths::ensure_data_dir()?;
    let state = crate::shared_state().await?;

    // Ensure the catalog is populated so the models map is real.
    let catalog = state.catalog.clone();
    if !catalog.load_cache().await {
        let store = state.store.read().await;
        let n = catalog.refresh(&store).await;
        eprintln!("catalog: {n} model(s)");
    }
    let models: Vec<ModelEntry> = catalog.models().await;
    if models.is_empty() {
        bail!(
            "catalog is empty — add at least one provider key (`claude-companion keys add`) and retry"
        );
    }
    let default = args.model.clone().or_else(|| pick_default_model(&models));
    if let Some(dm) = &default {
        if !models.iter().any(|m| &m.id == dm) {
            bail!("model '{dm}' not in catalog — pick one from `claude-companion models`");
        }
    }

    match args.agent.as_str() {
        "claude-code" | "claude" => {
            let entry = default
                .as_deref()
                .and_then(|d| models.iter().find(|m| m.id == d));
            setup_claude_code(&args, entry)
        }
        "codex" => {
            let entry = default
                .as_deref()
                .and_then(|d| models.iter().find(|m| m.id == d));
            setup_codex(&args, entry)
        }
        _ => setup_open_code(&args, &models, default.as_deref()),
    }
}

fn setup_open_code(args: &SetupArgs, models: &[ModelEntry], default: Option<&str>) -> Result<()> {
    let fragment = opencode::provider_fragment(&args.url, models, default);
    let auth = opencode::auth_fragment();

    if args.dry_run {
        println!("{}", serde_json::to_string_pretty(&fragment)?);
        println!("--- auth.json ---");
        println!("{}", serde_json::to_string_pretty(&auth)?);
        return Ok(());
    }

    write_json_merge(&opencode::config_path(), &fragment, opencode::merge_config)?;
    write_json_merge(&opencode::auth_path(), &auth, opencode::merge_config)?;

    for stale in opencode::stale_overrides() {
        clear_stale_options(&stale)?;
        println!(
            "cleared stale claude-companion options in {}",
            stale.display()
        );
    }

    println!("opencode configured:");
    println!("  config: {}", opencode::config_path().display());
    println!("  auth:   {}", opencode::auth_path().display());
    if let Some(dm) = default {
        println!("  model:  claude-companion/{dm}");
    }
    println!(
        "start the proxy with `claude-companion serve` (or `claude-companion serve --refresh`)"
    );
    Ok(())
}

fn setup_claude_code(args: &SetupArgs, model: Option<&ModelEntry>) -> Result<()> {
    let Some(model) = model else {
        bail!("could not pick a default model — pass --model (see `claude-companion models`)");
    };
    let fragment = claude_code::settings_fragment(&args.url, &model.id, model.context_length);

    if args.dry_run {
        println!("{}", serde_json::to_string_pretty(&fragment)?);
        return Ok(());
    }

    let path = claude_code::config_path();
    write_json_merge(&path, &fragment, claude_code::merge_settings)?;

    println!("claude-code configured:");
    println!("  settings: {}", path.display());
    println!(
        "  env:      ANTHROPIC_BASE_URL={} ANTHROPIC_MODEL={}",
        args.url, model.id
    );
    println!(
        "start the proxy with `claude-companion serve`, then run `claude` — \
         it will route through the local proxy."
    );
    Ok(())
}

fn setup_codex(args: &SetupArgs, model: Option<&ModelEntry>) -> Result<()> {
    let Some(model) = model else {
        bail!("could not pick a default model — pass --model (see `claude-companion models`)");
    };
    let block = codex::config_block(&args.url, &model.id, model.context_length);
    let env = codex::merge_env(&read_to_string_lossy(&codex::env_path()));

    if args.dry_run {
        println!("# {}", codex::config_path().display());
        println!("{block}");
        println!("# {}", codex::env_path().display());
        println!("{env}");
        return Ok(());
    }

    let cfg = codex::config_path();
    if let Some(dir) = cfg.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let existing = std::fs::read_to_string(&cfg).unwrap_or_default();
    std::fs::write(&cfg, codex::merge_config(&existing, &block))?;

    let env_path = codex::env_path();
    if let Some(dir) = env_path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(&env_path, env)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&env_path, std::fs::Permissions::from_mode(0o600))?;
    }

    println!("codex configured:");
    println!("  config: {}", cfg.display());
    println!("  env:    {} (0600)", env_path.display());
    println!("  model:  {}", model.id);
    println!(
        "start the proxy with `claude-companion serve`, then run `codex` — \
         it will route through the local proxy via the Responses API."
    );
    Ok(())
}

fn read_to_string_lossy(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

/// Provider preference for the default model — direct providers with reliable
/// free tiers first, aggregators and keyless tiers last. OpenRouter keys are
/// the most likely to be absent/invalid, so they rank near the bottom.
fn provider_rank(pid: &str) -> u8 {
    match pid {
        "google" => 0,
        "groq" => 1,
        "cerebras" => 2,
        "nvidia" => 3,
        "mistral" => 4,
        "zhipu" => 5,
        "huggingface" => 6,
        "siliconflow" => 7,
        "ollama-cloud" => 8,
        "ollama-local" => 8,
        "lm-studio" => 9,
        "reka" => 9,
        "llmtr" => 10,
        "routeway" => 11,
        "openrouter" => 12,
        "pollinations" => 13,
        _ => 14,
    }
}

/// Pick a sane default model: among models served by the best-ranked
/// provider, prefer a "flash"-class chat model. Catalog order is
/// alphabetical, so `models.first()` is usually an image or audio model —
/// never a good agent default.
fn pick_default_model(models: &[ModelEntry]) -> Option<String> {
    let best_rank = models
        .iter()
        .flat_map(|m| m.providers.keys().map(|p| provider_rank(p)))
        .min()?;
    let tier: Vec<&ModelEntry> = models
        .iter()
        .filter(|m| m.providers.keys().any(|p| provider_rank(p) == best_rank))
        .collect();
    tier.iter()
        .find(|m| m.id.contains("flash"))
        .or_else(|| tier.first())
        .map(|m| m.id.clone())
}

fn read_json(path: &Path) -> Result<Value> {
    match std::fs::read_to_string(path) {
        Ok(t) => Ok(serde_json::from_str(&t).unwrap_or_else(|_| json!({}))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(json!({})),
        Err(e) => Err(e.into()),
    }
}

fn write_json_merge(
    path: &Path,
    fragment: &Value,
    merge: fn(&Value, &Value) -> Value,
) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let existing = read_json(path)?;
    let merged = merge(&existing, fragment);
    let mut text = serde_json::to_string_pretty(&merged)?;
    text.push('\n');
    std::fs::write(path, text)?;
    Ok(())
}

fn clear_stale_options(path: &Path) -> Result<()> {
    let text = std::fs::read_to_string(path)?;
    let mut v: Value = serde_json::from_str(&text).with_context(|| {
        format!(
            "cannot parse {} (JSONC?) — edit it manually",
            path.display()
        )
    })?;
    if let Some(opts) = v
        .pointer_mut("/provider/claude-companion/options")
        .and_then(|o| o.as_object_mut())
    {
        opts.remove("apiKey");
        opts.remove("baseURL");
        if opts.is_empty() {
            // Leave an empty options object; harmless.
        }
    }
    std::fs::write(path, serde_json::to_string_pretty(&v)? + "\n")?;
    Ok(())
}

/// Interactive chat TUI over the in-process router.
pub async fn tui(args: TuiArgs) -> Result<()> {
    paths::ensure_data_dir()?;
    let state = crate::shared_state().await?;

    let catalog = state.catalog.clone();
    if !catalog.load_cache().await {
        let store = state.store.read().await;
        let n = catalog.refresh(&store).await;
        eprintln!("catalog: {n} model(s)");
    }
    let models = catalog.models().await;
    if models.is_empty() {
        bail!("catalog is empty — add a provider key (`claude-companion keys add`) first");
    }

    let model = match &args.model {
        Some(m) if models.iter().any(|e| &e.id == m) => m.clone(),
        Some(m) => bail!("model '{m}' not in catalog — pick one from `claude-companion models`"),
        None => pick_default_model(&models)
            .or_else(|| models.first().map(|m| m.id.clone()))
            .expect("non-empty catalog"),
    };

    crate::tui::app::run(state, model)
}

pub async fn doctor() -> Result<()> {
    let mut ok = true;
    let mut check = |name: &str, good: bool, detail: String| {
        println!("{} {:<28} {}", if good { "✓" } else { "✗" }, name, detail);
        if !good {
            ok = false;
        }
    };

    let keys_path = paths::keys_path();
    let store = Store::load()?;
    check(
        "key store",
        !store.is_empty(),
        format!("{} key(s) at {}", store.all().len(), keys_path.display()),
    );
    for k in store.all() {
        println!(
            "    {} ({}) enabled={} failures={}",
            k.id,
            k.provider.as_str(),
            k.enabled,
            k.failures
        );
    }

    let env_keys: Vec<String> = providers::all()
        .iter()
        .filter(|d| {
            std::iter::once(d.env_key)
                .chain(d.env_aliases.iter().copied())
                .any(|v| std::env::var(v).is_ok_and(|x| !x.trim().is_empty()))
        })
        .map(|d| format!("{}={}", d.env_key, d.id.as_str()))
        .collect();
    check(
        "env keys",
        !env_keys.is_empty(),
        if env_keys.is_empty() {
            "none set".into()
        } else {
            env_keys.join(", ")
        },
    );

    let state = crate::shared_state().await?;
    let fresh = state.catalog.load_cache().await;
    let n = state.catalog.models().await.len();
    check(
        "model catalog",
        fresh && n > 0,
        format!(
            "{n} model(s), cache {}",
            if fresh {
                "fresh"
            } else {
                "stale/missing — run `claude-companion serve --refresh` or `models --refresh`"
            }
        ),
    );

    let cfg = opencode::config_path();
    let configured = read_json(&cfg).ok().and_then(|v| {
        v.pointer("/provider/claude-companion/options/baseURL")
            .and_then(|b| b.as_str().map(str::to_string))
    });
    check(
        "opencode config",
        configured.is_some(),
        configured
            .map(|u| format!("baseURL={u}"))
            .unwrap_or_else(|| {
                format!(
                    "not configured — run `claude-companion setup opencode` (expected {})",
                    cfg.display()
                )
            }),
    );
    let auth_ok = opencode::auth_path().exists()
        && read_json(&opencode::auth_path())
            .ok()
            .and_then(|v| {
                v.pointer("/claude-companion/type")
                    .and_then(|t| t.as_str().map(str::to_string))
            })
            .as_deref()
            == Some("api");
    check(
        "opencode auth",
        auth_ok,
        format!("{}", opencode::auth_path().display()),
    );

    let cc_cfg = claude_code::config_path();
    let cc_base = read_json(&cc_cfg).ok().and_then(|v| {
        v.pointer("/env/ANTHROPIC_BASE_URL")
            .and_then(|b| b.as_str().map(str::to_string))
    });
    check(
        "claude-code config",
        cc_base.is_some(),
        cc_base
            .map(|u| format!("ANTHROPIC_BASE_URL={u}"))
            .unwrap_or_else(|| {
                format!(
                    "not configured — run `claude-companion setup --agent claude-code` (expected {})",
                    cc_cfg.display()
                )
            }),
    );

    let codex_cfg = codex::config_path();
    let codex_ok = std::fs::read_to_string(&codex_cfg)
        .map(|t| t.contains("[model_providers.claude-companion]"))
        .unwrap_or(false)
        && std::fs::read_to_string(codex::env_path())
            .map(|t| t.contains(&format!("{}=", codex::ENV_KEY)))
            .unwrap_or(false);
    check(
        "codex config",
        codex_ok,
        if codex_ok {
            format!("{}", codex_cfg.display())
        } else {
            format!(
                "not configured — run `claude-companion setup --agent codex` (expected {})",
                codex_cfg.display()
            )
        },
    );

    let ledger_path = paths::usage_ledger_path();
    let ledger_n = usage::load().len();
    check(
        "usage ledger",
        true,
        format!("{ledger_n} record(s) at {}", ledger_path.display()),
    );
    let quotas = usage::load_quotas();
    check(
        "usage quotas",
        true,
        if quotas.is_empty() {
            "none — `claude-companion quota set <provider> --daily-tokens N`".into()
        } else {
            format!("{} provider cap(s)", quotas.len())
        },
    );

    // Probe the local server if it happens to be running.
    let probe = Command::new("curl")
        .args(["-fsS", "-m", "2", "http://127.0.0.1:8787/health"])
        .output();
    if let Ok(out) = probe {
        check(
            "local server",
            out.status.success(),
            if out.status.success() {
                "responding on :8787".into()
            } else {
                "not running — `claude-companion serve`".into()
            },
        );
    }

    if !ok {
        std::process::exit(1);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn entry(id: &str, providers: &[&str]) -> ModelEntry {
        ModelEntry {
            id: id.into(),
            owned_by: None,
            context_length: None,
            providers: providers
                .iter()
                .map(|p| {
                    (
                        p.to_string(),
                        claude_companion_core::types::ProviderModelInfo {
                            key_label: None,
                            upstream_model: None,
                        },
                    )
                })
                .collect::<BTreeMap<_, _>>(),
        }
    }

    #[test]
    fn provider_rank_orders_known_providers() {
        assert!(provider_rank("google") < provider_rank("groq"));
        assert!(provider_rank("groq") < provider_rank("openrouter"));
        assert!(provider_rank("openrouter") < provider_rank("pollinations"));
        assert_eq!(provider_rank("unknown-provider"), 14);
    }

    #[test]
    fn pick_default_prefers_best_provider_and_flash() {
        let models = vec![
            entry("gemini-image", &["google"]),
            entry("gemini-2.5-flash", &["google"]),
            entry("llama", &["groq"]),
        ];
        // google ranks best; "flash" in the id wins over alphabetical first.
        assert_eq!(
            pick_default_model(&models).as_deref(),
            Some("gemini-2.5-flash")
        );
    }

    #[test]
    fn pick_default_falls_back_to_first_of_best_tier() {
        let models = vec![entry("zzz-model", &["groq"]), entry("aaa-model", &["groq"])];
        // No "flash" in id -> first catalog entry of the best tier wins.
        assert_eq!(pick_default_model(&models).as_deref(), Some("zzz-model"));
        assert_eq!(pick_default_model(&[]), None);
    }

    #[test]
    fn read_json_missing_and_malformed() {
        let dir = std::env::temp_dir().join(format!("ft-cli-{}", std::process::id()));
        let missing = dir.join("nope.json");
        assert_eq!(read_json(&missing).unwrap(), json!({}));

        let bad = dir.join("bad.json");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&bad, "{oops").unwrap();
        // Malformed JSON degrades to an empty object, not an error.
        assert_eq!(read_json(&bad).unwrap(), json!({}));

        let good = dir.join("good.json");
        std::fs::write(&good, r#"{"a":1}"#).unwrap();
        assert_eq!(read_json(&good).unwrap()["a"], json!(1));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn write_json_merge_preserves_existing_keys() {
        let dir = std::env::temp_dir().join(format!("ft-cli-w-{}", std::process::id()));
        let path = dir.join("nested/opencode.json");
        std::fs::create_dir_all(dir.join("nested")).unwrap();
        std::fs::write(&path, r#"{"model":"old/model","provider":{"other":{}}}"#).unwrap();

        let fragment = json!({
            "model": "claude-companion/m1",
            "provider": {"claude-companion": {"options": {"baseURL": "http://x/v1"}}}
        });
        write_json_merge(&path, &fragment, opencode::merge_config).unwrap();

        let merged: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        // Top-level model is replaced by the fragment; the other provider
        // survives the deep merge.
        assert_eq!(merged["model"], json!("claude-companion/m1"));
        assert!(merged["provider"]["other"].is_object());
        assert_eq!(
            merged["provider"]["claude-companion"]["options"]["baseURL"],
            json!("http://x/v1")
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn clear_stale_options_removes_key_and_baseurl() {
        let dir = std::env::temp_dir().join(format!("ft-cli-s-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("opencode.json");
        std::fs::write(
            &path,
            r#"{"provider":{"claude-companion":{"options":{"apiKey":"stale","baseURL":"http://old","keep":true}}}}"#,
        )
        .unwrap();

        clear_stale_options(&path).unwrap();
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let opts = &v["provider"]["claude-companion"]["options"];
        assert!(opts.get("apiKey").is_none());
        assert!(opts.get("baseURL").is_none());
        // Unrelated options are preserved.
        assert_eq!(opts["keep"], json!(true));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn clear_stale_options_errors_on_invalid_json() {
        let dir = std::env::temp_dir().join(format!("ft-cli-bad-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("opencode.jsonc");
        std::fs::write(&path, "// comment\n{").unwrap();
        assert!(clear_stale_options(&path).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn providers_command_lists_registry() {
        // Print-only — every registry entry must render without error.
        providers().unwrap();
    }

    #[test]
    fn usage_command_renders_summary_and_json() {
        usage(UsageArgs {
            json: false,
            provider: None,
        })
        .unwrap();
        usage(UsageArgs {
            json: true,
            provider: None,
        })
        .unwrap();
        // Unknown provider id is an error; known one prints (possibly
        // "no usage recorded").
        assert!(usage(UsageArgs {
            json: false,
            provider: Some("not-a-provider".into()),
        })
        .is_err());
        usage(UsageArgs {
            json: false,
            provider: Some("groq".into()),
        })
        .unwrap();
    }

    #[tokio::test]
    async fn keys_list_and_quota_list_are_read_only() {
        // List subcommands only read the store/quotas — safe to run.
        keys(KeysArgs {
            command: KeysCommand::List,
        })
        .await
        .unwrap();
        quota(QuotaArgs {
            command: QuotaCommand::List,
        })
        .unwrap();
        // Unknown provider errors before touching the store.
        assert!(keys(KeysArgs {
            command: KeysCommand::Add {
                provider: "bogus".into(),
                key: "k".into(),
                label: None,
            },
        })
        .await
        .is_err());
    }
}

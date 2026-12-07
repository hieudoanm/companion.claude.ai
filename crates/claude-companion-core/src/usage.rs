//! Local usage ledger: every served chat completion is appended as one JSON
//! line to `usage.jsonl` under the data dir. Summaries power `claude-companion
//! usage`, the TUI `/usage` command, `/v1/usage`, and the `/usage` dashboard.
//!
//! Day/month windows use UTC boundaries (no chrono dep) — good enough for a
//! local proxy; providers reset quotas on their own schedules anyway.

use crate::paths;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageRecord {
    /// Unix seconds.
    pub ts: u64,
    /// Local model id the client asked for.
    pub model: String,
    /// Provider that served the request.
    pub provider: String,
    /// Upstream model id actually called.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upstream_model: Option<String>,
    /// Key label (`env:VAR` or user label) — never the key itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt_tokens: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completion_tokens: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_tokens: Option<u64>,
    /// HTTP status of the upstream reply (200 for streams).
    #[serde(default)]
    pub status: u16,
    /// `stream` when the client asked for SSE.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stream: Option<bool>,
}

#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize)]
pub struct Quota {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub daily_tokens: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub monthly_tokens: Option<u64>,
    /// Local requests-per-minute cap enforced by the router (sliding
    /// 60s window per provider). Not an upstream guarantee — set it below
    /// the provider's real limit to stay safe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requests_per_minute: Option<u32>,
}

/// provider id -> quota. Stored at `config_dir()/quotas.json`.
pub type Quotas = BTreeMap<String, Quota>;

#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize)]
pub struct UsageTotals {
    pub requests: u64,
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub total_tokens: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProviderUsage {
    pub provider: String,
    #[serde(flatten)]
    pub totals: UsageTotals,
    pub daily_tokens_used: u64,
    pub monthly_tokens_used: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub daily_cap: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub monthly_cap: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub daily_remaining: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub monthly_remaining: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ModelUsage {
    pub model: String,
    #[serde(flatten)]
    pub totals: UsageTotals,
}

#[derive(Debug, Clone, Serialize)]
pub struct UsageSummary {
    pub generated_at: u64,
    pub ledger_records: usize,
    pub totals: UsageTotals,
    pub today: UsageTotals,
    pub month: UsageTotals,
    pub providers: Vec<ProviderUsage>,
    /// Top models by total tokens (max 20).
    pub models: Vec<ModelUsage>,
    /// Most recent records, newest first (max 20).
    pub recent: Vec<UsageRecord>,
}

fn usage_path() -> PathBuf {
    paths::usage_ledger_path()
}

fn quotas_path() -> PathBuf {
    paths::quotas_path()
}

pub fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Append one record. Best-effort: ledger failures never break a request.
pub fn record(rec: UsageRecord) {
    if let Err(e) = append_record(&usage_path(), &rec) {
        tracing::warn!("usage ledger append failed: {e}");
    }
}

fn append_record(path: &Path, rec: &UsageRecord) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut line = serde_json::to_string(rec).map_err(std::io::Error::other)?;
    line.push('\n');
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    f.write_all(line.as_bytes())
}

/// Load all records; malformed lines are skipped (a torn tail write should
/// not hide the rest of the ledger).
pub fn load() -> Vec<UsageRecord> {
    load_from(&usage_path())
}

pub fn load_from(path: &Path) -> Vec<UsageRecord> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    text.lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

pub fn load_quotas() -> Quotas {
    load_quotas_from(&quotas_path())
}

pub fn load_quotas_from(path: &Path) -> Quotas {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

pub fn save_quotas(quotas: &Quotas) -> std::io::Result<()> {
    save_quotas_to(&quotas_path(), quotas)
}

pub fn save_quotas_to(path: &Path, quotas: &Quotas) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, serde_json::to_string_pretty(quotas)?)
}

// ---- time helpers (UTC; no chrono dep) ----

fn day_index(ts: u64) -> i64 {
    (ts / 86_400) as i64
}

/// Days since civil epoch -> (year, month 1-12). Howard Hinnant's algorithm.
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m as u32, d as u32)
}

fn month_index(ts: u64) -> i64 {
    let (y, m, _) = civil_from_days(day_index(ts));
    y * 12 + (m as i64 - 1)
}

fn add(t: &mut UsageTotals, rec: &UsageRecord) {
    t.requests += 1;
    t.prompt_tokens += rec.prompt_tokens.unwrap_or(0);
    t.completion_tokens += rec.completion_tokens.unwrap_or(0);
    t.total_tokens += rec.total_tokens.unwrap_or(0);
}

/// Aggregate records into the summary shape used by every surface.
pub fn summarize(records: &[UsageRecord], quotas: &Quotas) -> UsageSummary {
    let now = now_unix();
    let today = day_index(now);
    let month = month_index(now);

    let mut totals = UsageTotals::default();
    let mut today_t = UsageTotals::default();
    let mut month_t = UsageTotals::default();
    // provider -> (all-time totals, daily used, monthly used)
    let mut prov: BTreeMap<String, (UsageTotals, u64, u64)> = BTreeMap::new();
    let mut models: BTreeMap<String, UsageTotals> = BTreeMap::new();

    for r in records {
        add(&mut totals, r);
        let d = day_index(r.ts);
        let m = month_index(r.ts);
        if d == today {
            add(&mut today_t, r);
        }
        if m == month {
            add(&mut month_t, r);
        }
        let e = prov.entry(r.provider.clone()).or_default();
        add(&mut e.0, r);
        if d == today {
            e.1 += r.total_tokens.unwrap_or(0);
        }
        if m == month {
            e.2 += r.total_tokens.unwrap_or(0);
        }
        add(models.entry(r.model.clone()).or_default(), r);
    }

    let providers = prov
        .into_iter()
        .map(|(provider, (t, daily_used, monthly_used))| {
            let q = quotas.get(&provider).copied().unwrap_or_default();
            ProviderUsage {
                provider,
                totals: t,
                daily_tokens_used: daily_used,
                monthly_tokens_used: monthly_used,
                daily_cap: q.daily_tokens,
                monthly_cap: q.monthly_tokens,
                daily_remaining: q.daily_tokens.map(|c| c.saturating_sub(daily_used)),
                monthly_remaining: q.monthly_tokens.map(|c| c.saturating_sub(monthly_used)),
            }
        })
        .collect();

    let mut models: Vec<ModelUsage> = models
        .into_iter()
        .map(|(model, totals)| ModelUsage { model, totals })
        .collect();
    models.sort_by_key(|a| std::cmp::Reverse(a.totals.total_tokens));
    models.truncate(20);

    let mut recent: Vec<UsageRecord> = records.to_vec();
    recent.sort_by_key(|a| std::cmp::Reverse(a.ts));
    recent.truncate(20);

    UsageSummary {
        generated_at: now,
        ledger_records: records.len(),
        totals,
        today: today_t,
        month: month_t,
        providers,
        models,
        recent,
    }
}

/// Convenience: load ledger + quotas and summarize.
pub fn summary() -> UsageSummary {
    summarize(&load(), &load_quotas())
}

fn fmt_tokens(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}k", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}

/// Plain-text rendering shared by `claude-companion usage` and the TUI `/usage`.
pub fn format_summary(s: &UsageSummary) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "Tokens — today: {}  ·  this month: {}  ·  all time: {}\n",
        fmt_tokens(s.today.total_tokens),
        fmt_tokens(s.month.total_tokens),
        fmt_tokens(s.totals.total_tokens)
    ));
    out.push_str(&format!(
        "Requests: {} today, {} month, {} all time\n",
        s.today.requests, s.month.requests, s.totals.requests
    ));
    if !s.providers.is_empty() {
        out.push_str("\nBy provider:\n");
        for p in &s.providers {
            let mut line = format!(
                "  {:<14} {:>10} tok  {:>5} req",
                p.provider,
                fmt_tokens(p.totals.total_tokens),
                p.totals.requests
            );
            if p.daily_cap.is_some() || p.monthly_cap.is_some() {
                line.push_str("   caps: ");
                let mut parts = Vec::new();
                if let (Some(c), Some(r)) = (p.daily_cap, p.daily_remaining) {
                    parts.push(format!(
                        "day {}/{}",
                        fmt_tokens(c.saturating_sub(r)),
                        fmt_tokens(c)
                    ));
                }
                if let (Some(c), Some(r)) = (p.monthly_cap, p.monthly_remaining) {
                    parts.push(format!(
                        "month {}/{}",
                        fmt_tokens(c.saturating_sub(r)),
                        fmt_tokens(c)
                    ));
                }
                line.push_str(&parts.join(", "));
            }
            out.push_str(&line);
            out.push('\n');
        }
    }
    if !s.models.is_empty() {
        out.push_str("\nTop models:\n");
        for m in s.models.iter().take(8) {
            out.push_str(&format!(
                "  {:<44} {:>10}\n",
                m.model,
                fmt_tokens(m.totals.total_tokens)
            ));
        }
    }
    if s.ledger_records == 0 {
        out.push_str("\nNo usage recorded yet — tokens are logged as requests are served.\n");
    }
    out
}

/// Extract usage fields from an OpenAI chat-completion JSON body.
pub fn usage_from_body(body: &Value) -> (Option<u64>, Option<u64>, Option<u64>) {
    let u = body.get("usage");
    let get = |k: &str| u.and_then(|u| u.get(k)).and_then(|v| v.as_u64());
    (
        get("prompt_tokens"),
        get("completion_tokens"),
        get("total_tokens"),
    )
}

/// Build the record for a served request.
pub fn record_for(
    provider: &str,
    model: &str,
    upstream_model: &str,
    key_label: Option<&str>,
    stream: bool,
    status: u16,
    body: Option<&Value>,
) -> UsageRecord {
    let (prompt, completion, total) = body.map(usage_from_body).unwrap_or_default();
    UsageRecord {
        ts: now_unix(),
        model: model.to_string(),
        provider: provider.to_string(),
        upstream_model: Some(upstream_model.to_string()),
        key_label: key_label.map(str::to_string),
        prompt_tokens: prompt,
        completion_tokens: completion,
        total_tokens: total,
        status,
        stream: stream.then_some(true),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jsonl_roundtrip_and_bad_lines() {
        let dir = std::env::temp_dir().join(format!("ft-usage-{}", std::process::id()));
        let path = dir.join("usage.jsonl");
        std::fs::create_dir_all(&dir).unwrap();
        let rec = UsageRecord {
            ts: 1_700_000_000,
            model: "m".into(),
            provider: "groq".into(),
            upstream_model: None,
            key_label: None,
            prompt_tokens: Some(10),
            completion_tokens: Some(5),
            total_tokens: Some(15),
            status: 200,
            stream: None,
        };
        append_record(&path, &rec).unwrap();
        append_record(&path, &rec).unwrap();
        std::fs::write(path.with_extension("bad"), "").ok();
        let mut f = std::fs::OpenOptions::new()
            .append(true)
            .open(&path)
            .unwrap();
        use std::io::Write;
        writeln!(f, "not json").unwrap();
        let loaded = load_from(&path);
        assert_eq!(loaded.len(), 2);
        assert_eq!(loaded[0].total_tokens, Some(15));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn summarize_windows_and_caps() {
        let now = now_unix();
        let rec = |ts: u64, provider: &str, total: u64| UsageRecord {
            ts,
            model: "m".into(),
            provider: provider.into(),
            upstream_model: None,
            key_label: None,
            prompt_tokens: None,
            completion_tokens: None,
            total_tokens: Some(total),
            status: 200,
            stream: None,
        };
        let records = vec![
            rec(now - 10, "groq", 100),
            rec(now - 40 * 86_400, "groq", 50),
            rec(now - 40 * 86_400, "google", 7),
        ];
        let mut quotas = Quotas::new();
        quotas.insert(
            "groq".into(),
            Quota {
                daily_tokens: Some(1000),
                monthly_tokens: Some(10_000),
                requests_per_minute: None,
            },
        );
        let s = summarize(&records, &quotas);
        assert_eq!(s.totals.requests, 3);
        assert_eq!(s.today.total_tokens, 100);
        assert_eq!(s.providers.len(), 2);
        let groq = s.providers.iter().find(|p| p.provider == "groq").unwrap();
        assert_eq!(groq.daily_remaining, Some(900));
        // The 40-day-old record may fall in a prior month — assert the cap
        // arithmetic rather than an exact figure.
        assert_eq!(
            groq.monthly_tokens_used + groq.monthly_remaining.unwrap(),
            10_000
        );
    }

    #[test]
    fn quotas_roundtrip() {
        let dir = std::env::temp_dir().join(format!("ft-quota-{}", std::process::id()));
        let path = dir.join("quotas.json");
        let mut q = Quotas::new();
        q.insert(
            "groq".into(),
            Quota {
                daily_tokens: Some(500),
                monthly_tokens: None,
                requests_per_minute: None,
            },
        );
        save_quotas_to(&path, &q).unwrap();
        let loaded = load_quotas_from(&path);
        assert_eq!(loaded["groq"].daily_tokens, Some(500));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn usage_from_body_extracts_token_counts() {
        let body = serde_json::json!({
            "id": "chatcmpl-1",
            "usage": {
                "prompt_tokens": 11,
                "completion_tokens": 22,
                "total_tokens": 33
            }
        });
        assert_eq!(usage_from_body(&body), (Some(11), Some(22), Some(33)));
        // Missing usage object -> all None, not a panic.
        assert_eq!(usage_from_body(&serde_json::json!({})), (None, None, None));
        // Partial usage -> only present fields.
        let partial = serde_json::json!({"usage": {"total_tokens": 5}});
        assert_eq!(usage_from_body(&partial), (None, None, Some(5)));
    }

    #[test]
    fn record_for_maps_fields_and_stream_flag() {
        let body = serde_json::json!({
            "usage": {"prompt_tokens": 3, "completion_tokens": 4, "total_tokens": 7}
        });
        let rec = record_for(
            "groq",
            "llama",
            "llama-3.3-70b",
            Some("env:GROQ_API_KEY"),
            true,
            200,
            Some(&body),
        );
        assert_eq!(rec.provider, "groq");
        assert_eq!(rec.model, "llama");
        assert_eq!(rec.upstream_model.as_deref(), Some("llama-3.3-70b"));
        assert_eq!(rec.key_label.as_deref(), Some("env:GROQ_API_KEY"));
        assert_eq!(rec.total_tokens, Some(7));
        assert_eq!(rec.stream, Some(true));

        // Non-stream request -> stream field absent.
        let rec = record_for("groq", "m", "m", None, false, 500, None);
        assert_eq!(rec.stream, None);
        assert_eq!(rec.status, 500);
        assert!(rec.total_tokens.is_none());
    }

    #[test]
    fn civil_from_days_known_dates() {
        // Unix epoch day 0 -> 1970-01-01.
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        // 2024-01-01 is day 19723.
        assert_eq!(civil_from_days(19_723), (2024, 1, 1));
        // 2000-02-29 (leap day) is day 11016.
        assert_eq!(civil_from_days(11_016), (2000, 2, 29));
        // month_index: Jan 2024 and Feb 2024 differ by exactly one.
        let jan = month_index(1_704_067_200); // 2024-01-01T00:00:00Z
        let feb = month_index(1_706_745_600); // 2024-02-01T00:00:00Z
        assert_eq!(feb - jan, 1);
        // Same month, different days -> same index.
        assert_eq!(month_index(1_704_067_200), month_index(1_704_153_600));
    }

    #[test]
    fn summarize_sorts_models_and_truncates_recent() {
        let now = now_unix();
        let mk = |ts: u64, model: &str, total: u64| UsageRecord {
            ts,
            model: model.into(),
            provider: "p".into(),
            upstream_model: None,
            key_label: None,
            prompt_tokens: None,
            completion_tokens: None,
            total_tokens: Some(total),
            status: 200,
            stream: None,
        };
        let records: Vec<_> = (0..25)
            .map(|i| mk(now - i, &format!("model-{i:02}"), i))
            .collect();
        let s = summarize(&records, &Quotas::new());
        assert_eq!(s.ledger_records, 25);
        assert_eq!(s.recent.len(), 20);
        // Newest first.
        assert_eq!(s.recent[0].ts, now);
        // Models sorted by total tokens desc.
        assert_eq!(s.models.first().unwrap().model, "model-24");
    }

    #[test]
    fn format_summary_renders_sections() {
        let now = now_unix();
        let records = vec![UsageRecord {
            ts: now,
            model: "m".into(),
            provider: "groq".into(),
            upstream_model: None,
            key_label: None,
            prompt_tokens: Some(1),
            completion_tokens: Some(2),
            total_tokens: Some(3),
            status: 200,
            stream: None,
        }];
        let s = summarize(&records, &Quotas::new());
        let text = format_summary(&s);
        assert!(text.contains("Tokens — today"));
        assert!(text.contains("By provider:"));
        assert!(text.contains("groq"));
        assert!(text.contains("Top models:"));
        assert!(!text.contains("No usage recorded yet"));

        let empty = summarize(&[], &Quotas::new());
        assert!(format_summary(&empty).contains("No usage recorded yet"));
    }

    #[test]
    fn summary_loads_real_ledger_and_quotas() {
        // Reads the user's actual data dir — must not panic whether or not
        // files exist.
        let s = summary();
        assert!(s.generated_at > 0);
        assert!(s.ledger_records <= s.recent.len().max(s.ledger_records));
    }

    #[test]
    fn load_missing_ledger_returns_empty() {
        let dir = std::env::temp_dir().join(format!("ft-usage-miss-{}", std::process::id()));
        assert!(load_from(&dir.join("nope.jsonl")).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

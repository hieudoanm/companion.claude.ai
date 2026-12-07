//! Codex CLI integration — writes the managed provider block into
//! `$CODEX_HOME/config.toml` (default `~/.codex/config.toml`) and the
//! placeholder key into `$CODEX_HOME/.env`, mirroring freellmapi's
//! `setup-codex` generator. Codex reads exactly one config file; named
//! profiles are `[profiles.NAME]` tables in that same file.
//!
//! TOML constraint: top-level keys (`model`, `model_provider`, …) must
//! appear before the first `[table]` header, so the managed block is
//! inserted ahead of any existing tables rather than appended.

use std::path::PathBuf;

pub const ENV_KEY: &str = "CLAUDE_COMPANION_API_KEY";

/// Key written to `.env`. The local server ignores it; Codex only needs
/// the variable to exist so `env_key` resolves.
pub const LOCAL_API_KEY: &str = "claude-companion-local";

const START: &str = "# claude-companion:start";
const END: &str = "# claude-companion:end";

pub fn codex_home() -> PathBuf {
    std::env::var_os("CODEX_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            dirs::home_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join(".codex")
        })
}

pub fn config_path() -> PathBuf {
    codex_home().join("config.toml")
}

pub fn env_path() -> PathBuf {
    codex_home().join(".env")
}

/// The managed TOML block. `context` is the model's context window;
/// auto-compact trips at 90% (floor 16k) like freellmapi's generator.
pub fn config_block(base_url: &str, model: &str, context: Option<u64>) -> String {
    let ctx = context.unwrap_or(128_000);
    let compact = (ctx * 9 / 10).max(16_000);
    format!(
        "{START}\n\
         model = {}\n\
         model_provider = \"claude-companion\"\n\
         model_context_window = {ctx}\n\
         model_auto_compact_token_limit = {compact}\n\
         tool_output_token_limit = 20000\n\
         \n\
         [model_providers.claude-companion]\n\
         name = \"Claude Companion\"\n\
         base_url = {}\n\
         wire_api = \"responses\"\n\
         env_key = \"{ENV_KEY}\"\n\
         requires_openai_auth = false\n\
         {END}\n",
        toml_str(model),
        toml_str(&format!("{}/v1", base_url.trim_end_matches('/'))),
    )
}

fn toml_str(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Insert `block` into existing config.toml text: strip any previous
/// managed block, then place the new one before the first `[table]`
/// header so its top-level keys stay top-level. Content outside the
/// managed markers is preserved verbatim.
pub fn merge_config(existing: &str, block: &str) -> String {
    let mut kept: Vec<&str> = Vec::new();
    let mut in_block = false;
    for line in existing.lines() {
        let t = line.trim();
        if t == START {
            in_block = true;
            continue;
        }
        if t == END {
            in_block = false;
            continue;
        }
        if !in_block {
            kept.push(line);
        }
    }
    // Drop leading/trailing blank lines left by a removed block.
    while kept.first().is_some_and(|l| l.trim().is_empty()) {
        kept.remove(0);
    }
    while kept.last().is_some_and(|l| l.trim().is_empty()) {
        kept.pop();
    }

    let insert_at = kept
        .iter()
        .position(|l| l.trim_start().starts_with('['))
        .unwrap_or(kept.len());
    let mut out = String::new();
    for line in &kept[..insert_at] {
        out.push_str(line);
        out.push('\n');
    }
    out.push_str(block);
    out.push('\n');
    for line in &kept[insert_at..] {
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// `.env` content with our key set and every other variable preserved.
pub fn merge_env(existing: &str) -> String {
    let mut lines: Vec<String> = existing
        .lines()
        .filter(|l| !l.trim_start().starts_with(&format!("{ENV_KEY}=")))
        .map(str::to_string)
        .collect();
    while lines.last().is_some_and(|l| l.trim().is_empty()) {
        lines.pop();
    }
    lines.push(format!("{ENV_KEY}={LOCAL_API_KEY}"));
    let mut out = lines.join("\n");
    out.push('\n');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_has_required_keys() {
        let b = config_block("http://127.0.0.1:8787", "gpt-4o-mini", Some(128_000));
        assert!(b.contains("model_provider = \"claude-companion\""));
        assert!(b.contains("wire_api = \"responses\""));
        assert!(b.contains("base_url = \"http://127.0.0.1:8787/v1\""));
        assert!(b.contains("env_key = \"CLAUDE_COMPANION_API_KEY\""));
        assert!(b.contains("requires_openai_auth = false"));
        assert!(b.contains("model_context_window = 128000"));
        assert!(b.contains("model_auto_compact_token_limit = 115200"));
        assert!(b.starts_with(START));
        assert!(b.trim_end().ends_with(END));
    }

    #[test]
    fn merge_inserts_before_first_table() {
        let existing = "# my codex config\nfoo = 1\n\n[profiles.work]\nmodel = \"x\"\n";
        let block = config_block("http://h:1", "m", None);
        let merged = merge_config(existing, &block);
        // Top-level managed keys precede every table header.
        let model_pos = merged
            .find("model_provider = \"claude-companion\"")
            .unwrap();
        let table_pos = merged.find("[profiles.work]").unwrap();
        assert!(model_pos < table_pos);
        // Original content preserved.
        assert!(merged.contains("foo = 1"));
        assert!(merged.contains("[profiles.work]"));
        assert!(merged.contains("[model_providers.claude-companion]"));
    }

    #[test]
    fn merge_replaces_previous_block() {
        let block_v1 = config_block("http://a:1", "m1", None);
        let once = merge_config("", &block_v1);
        let block_v2 = config_block("http://b:2", "m2", None);
        let twice = merge_config(&once, &block_v2);
        assert_eq!(twice.matches(START).count(), 1);
        assert!(twice.contains("http://b:2/v1"));
        assert!(!twice.contains("http://a:1/v1"));
    }

    #[test]
    fn merge_env_preserves_and_updates() {
        let existing = "OTHER=1\nCLAUDE_COMPANION_API_KEY=old\n";
        let out = merge_env(existing);
        assert!(out.contains("OTHER=1"));
        assert!(out.contains("CLAUDE_COMPANION_API_KEY=claude-companion-local"));
        assert!(!out.contains("=old"));
        assert_eq!(out.matches(ENV_KEY).count(), 1);
    }
}

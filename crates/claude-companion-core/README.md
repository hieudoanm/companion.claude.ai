# claude-companion-core

Library for the local OpenAI-compatible LLM proxy: `providers.rs` (static
registry of OpenAI-compatible providers), `keys.rs` (JSON key store, 0600),
`catalog.rs` (union of upstream `/models`, 15-min disk cache), `router.rs`
(failover across credentials, in-memory benches), `server.rs` (axum
`/v1/models`, `/v1/chat/completions`, `/v1/messages` Anthropic API,
`/v1/responses` OpenAI Responses API, `/v1/embeddings`, `/health`),
`anthropic.rs` + `responses.rs` (API ⇄ Chat Completions translation + SSE),
`agents/` (`open-code.rs` — opencode.json + auth.json generation;
`claude-code.rs` — ~/.claude/settings.json env generation; `codex.rs` —
$CODEX_HOME/config.toml managed block + .env key), `paths.rs` (XDG dirs),
`types.rs`, `usage.rs` (JSONL ledger + quotas incl. per-provider
`requests_per_minute` enforced by the router's sliding window),
`dashboard.html`.

## Purpose

Core library for the Claude Usage Widget local LLM proxy — aggregates
free-tier LLM providers behind a localhost `/v1` endpoint for use with
Claude Code, Codex CLI, and OpenCode.

## Conventions

- Loopback only — the proxy holds plaintext keys; never bind a public
  interface by default.
- Provider registry entries must speak OpenAI Chat Completions + `/models`
  natively. Non-OpenAI dialects need a dedicated adapter, not a registry entry.
- Key material never appears in logs, errors, or `bench_key` fingerprints.
- OpenCode's config schema is strict: `provider.<id>.options.apiKey` must be
  a string or absent — `null` gets the whole provider skipped.
- `anthropic.rs` and `responses.rs` always call upstreams non-streaming
  and re-emit buffered replies as client-format SSE when `stream: true` —
  don't "optimize" them into pass-through streams or failover/benching breaks.
- `models/` prefix stripping for Google happens in `catalog.rs` —
  `upstream_model` preserves the real upstream id.

## Commands

```bash
cargo test -p claude-companion-core
cargo clippy -p claude-companion-core --all-targets -- -D warnings
cargo fmt -p claude-companion-core -- --check
```

## Validation

`cargo test -p claude-companion-core`; workspace clippy `-D warnings` + fmt clean.

See [`AGENTS.md`](AGENTS.md) for the full implementation contract.

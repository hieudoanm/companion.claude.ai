# claude-companion-cli

The `claude-companion` binary (clap): `serve`, `keys`, `models`, `providers`,
`setup` (alias `opencode`), `doctor`, `system` (hw specs + which embedded open
models fit), `usage`, `quota`, `tui` (ratatui chat client over the
in-process router — `src/tui/`). Thin CLI layer over `claude-companion-core`.
`models --local` lists the static open-weight list embedded in core
(`open_models.rs` + `open_models.json`).

## Purpose

Command-line interface for the Claude Usage Widget local LLM proxy — serves
an OpenAI-compatible `/v1` endpoint, manages provider keys, and configures
agent integrations (Claude Code, Codex CLI, OpenCode).

## Conventions

- CLI owns argument parsing and I/O; provider/router logic stays in core.
- `setup --agent opencode|claude-code|codex` writes user config files — always
  show what will be written before overwriting (`--dry-run` prints).

## Commands

```bash
cargo run -p claude-companion-cli -- --help
cargo run -p claude-companion-cli -- serve   # proxy on :8787 (make serve)
cargo test -p claude-companion-cli
cargo clippy -p claude-companion-cli --all-targets -- -D warnings
cargo fmt -p claude-companion-cli -- --check
```

## Validation

`cargo test -p claude-companion-cli`; `make serve` smoke-run from repo root.

See [`AGENTS.md`](AGENTS.md) for the full implementation contract.

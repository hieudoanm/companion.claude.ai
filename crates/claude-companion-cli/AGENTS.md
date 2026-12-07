# AGENTS.md — crates/claude-companion-cli (`claude-companion`)

The `claude-companion` binary (clap): `serve`, `keys`, `models`, `providers`,
`setup` (alias `opencode`), `doctor`, `system` (hw specs + which embedded open
models fit), `usage`, `quota`, `tui` (ratatui chat client over the
in-process router — `src/tui/`). Thin CLI layer over `claude-companion-core`.
`models --local` lists the static open-weight list embedded in core
(`open_models.rs` + `open_models.json`).

## Commands

```bash
cargo run -p claude-companion-cli -- --help
cargo run -p claude-companion-cli -- serve   # proxy on :8787 (make serve)
cargo test -p claude-companion-cli
```

## Conventions

- CLI owns argument parsing and I/O; provider/router logic stays in core.
- `setup --agent opencode|claude-code|codex` writes user config files — always
  show what will be written before overwriting (`--dry-run` prints).

## Validation

`cargo test -p claude-companion-cli`; `make serve` smoke-run from repo root.

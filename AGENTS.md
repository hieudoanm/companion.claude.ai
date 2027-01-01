# AGENTS.md — Claude Companion

Browser extension for Claude plan usage tracking, plus `claude-companion` — a
local OpenAI-compatible proxy for free-tier LLM providers (Rust).

## Structure

```text
companion.claude.ai/
├── crates/
│   ├── claude-companion-core/  # lib: providers, keys, catalog, router, server,
│   │                           #   anthropic.rs (Messages API ⇄ Chat Completions),
│   │                           #   agents/ (open-code, claude-code config generators)
│   └── claude-companion-cli/   # `claude-companion` binary (clap) + ratatui TUI
├── packages/
│   ├── extensions/
│   │   └── browsers/  # Browser extension (MV2 + MV3) — usage widget on claude.ai
│   └── landing/       # Next.js static-export site → GitHub Pages
├── assets/            # branding SVGs + generated PNGs + demo media
├── scripts/           # install.sh / install-local.sh for the extension
├── Makefile           # cargo shortcuts: make serve / models / keys / test
└── .github/workflows/ # CI: extension quality/build, release, landing deploy
```

## Commands

```bash
pnpm install
pnpm --filter @companion.claude.ai/browser build    # extension → dist/v2 + dist/v3
pnpm --filter @companion.claude.ai/browser package  # also produces download/*.zip + *.xpi + *.crx

cargo build --workspace                  # Rust workspace (crates/*)
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
make serve        # claude-companion proxy on :8787
make install      # install binary to ~/.local/bin
```

## Conventions

- pnpm 12 + Node 26, Turborepo; Husky + commitlint (Conventional Commits).
- Rust: edition 2021, dependency versions pinned with `=` in the root
  `Cargo.toml` `[workspace.dependencies]`; loopback-only proxy, key material
  never in logs. Per-crate details live in each crate's `AGENTS.md`.
- Extension host permissions stay scoped to `claude.ai` / `*.claude.ai`.
- Release asset names `claude-companion-v{2,3}.{zip,xpi,crx}` are a contract
  shared by the extension Makefile, `scripts/install*.sh`, and the landing
  downloads page.
- Per-package conventions live in each package's `AGENTS.md`.

## Validation

```bash
pnpm typecheck
pnpm lint
pnpm test
pnpm build
cargo test --workspace && cargo clippy --workspace --all-targets -- -D warnings
```

# Claude Companion tools

[![CI](https://github.com/hieudoanm/companion.claude.ai/actions/workflows/ci.yaml/badge.svg)](https://github.com/hieudoanm/companion.claude.ai/actions/workflows/ci.yaml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Browser extension for [claude.ai](https://claude.ai) that shows your Claude plan
usage (5-hour session and weekly windows) in a floating widget — plus
`claude-companion`, a Rust CLI that runs a local proxy aggregating free-tier LLM
providers for Claude Code and OpenCode.

## Screenshots

![Terminal install of the browser extension](assets/demo/png/terminal.png)

|                                                      |                                                             |
| ---------------------------------------------------- | ----------------------------------------------------------- |
| ![Landing](packages/landing/screenshots/00-home.png) | ![Downloads](packages/landing/screenshots/01-downloads.png) |

## Repository layout

```text
companion.claude.ai/
├── crates/
│   ├── claude-companion-core/  # lib: providers, keys, catalog, router, server,
│   │                           #   anthropic.rs + responses.rs (API ⇄ Chat
│   │                           #   Completions), agents/ (opencode, claude-code,
│   │                           #   codex generators)
│   └── claude-companion-cli/   # `claude-companion` binary (clap) + ratatui TUI
├── packages/
│   ├── extensions/
│   │   └── browsers/  # Browser extension (MV2 + MV3) — usage widget on claude.ai
│   └── landing/       # @claudeai/landing — Next.js static site → GitHub Pages
├── scripts/           # install.sh / install-local.sh (extension + CLI)
└── docs/              # product spec (00–12)
```

## claude-companion CLI

Local OpenAI-compatible proxy (`/v1/chat/completions`, `/v1/responses`) **and**
Anthropic Messages API (`/v1/messages`) over free-tier providers — failover
across keys, in-memory benches, usage ledger. Loopback only.

```bash
cargo build --release -p claude-companion-cli   # or: scripts/install.sh --cli

claude-companion keys add groq gsk_...          # provider keys (see `providers`)
claude-companion serve                          # proxy on :8787
claude-companion setup --agent claude-code      # ~/.claude/settings.json
claude-companion setup --agent codex            # ~/.codex/config.toml + .env
claude-companion setup --agent opencode         # opencode.json + auth.json
claude-companion doctor                         # check wiring
```

Prebuilt binaries ship in each `latest` release as
`cli-claude-companion-<target-triple>[.exe]` (macOS arm64/x86_64, Linux x86_64,
Windows x86_64).

## Browser extension

```bash
pnpm install
pnpm --filter @claudeai/browser build    # extension → dist/v2 + dist/v3
pnpm --filter @claudeai/browser package  # also produces download/*.zip + *.xpi + *.crx

cargo build --workspace && cargo test --workspace   # CLI (see crates/*/AGENTS.md)
```

Load `packages/extensions/browsers/typescript/dist/v3` via `chrome://extensions`
→ Load unpacked, then open claude.ai — the usage widget appears top-right.

## Validation

```bash
pnpm typecheck
pnpm lint
pnpm test
pnpm build
```

Per-package conventions live in each package's `AGENTS.md`.

## License

[MIT](LICENSE)

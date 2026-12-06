# 11 — Deployment

- **Extension:** `pnpm --filter @claudeai/browser package` →
  `download/claude-usage-v{2,3}.{zip,xpi,crx}` (artifact names are a
  contract shared by the Makefile, `scripts/install*.sh`, and the landing
  downloads page).
- **Landing:** `packages/landing` static export → GitHub Pages via CI.
- **Install:** `scripts/install.sh` fetches prebuilt release artifacts;
  `install-local.sh` builds from the checkout.
- **CLI:** `cargo build --release -p claude-companion-cli` →
  `cli-claude-companion-<target-triple>[.exe]` artifacts (macOS arm64/x86_64,
  Linux x86_64, Windows x86_64), published into the same `latest` release as
  the extension assets. `scripts/install.sh --cli` /
  `install-local.sh --cli` install the binary to `~/.local/bin`.

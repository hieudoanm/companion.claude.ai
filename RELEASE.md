## Claude Companion browser extension — latest build

A free, open-source browser extension that shows your Claude plan usage — the
5-hour session window and the weekly allowance — in a floating widget on
claude.ai, fetched live from the same-origin usage API. No account, no
telemetry, no data leaving your browser.

### Downloads

| Browser                | Assets                                                                                                                                                                                                                                                                                                                                                                                     |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Chromium (MV3)         | [claude-companion-v3.crx](https://github.com/hieudoanm/companion.claude.ai/releases/latest/download/claude-companion-v3.crx) · [claude-companion-v3.zip](https://github.com/hieudoanm/companion.claude.ai/releases/latest/download/claude-companion-v3.zip) · [claude-companion-v3.xpi](https://github.com/hieudoanm/companion.claude.ai/releases/latest/download/claude-companion-v3.xpi) |
| Firefox / legacy (MV2) | [claude-companion-v2.xpi](https://github.com/hieudoanm/companion.claude.ai/releases/latest/download/claude-companion-v2.xpi) · [claude-companion-v2.zip](https://github.com/hieudoanm/companion.claude.ai/releases/latest/download/claude-companion-v2.zip)                                                                                                                                |

Or install from the command line:

```sh
curl -fsSL https://raw.githubusercontent.com/hieudoanm/companion.claude.ai/master/scripts/install.sh | bash
# flags: --chrome (default) | --firefox | --legacy | --all
```

### Install

- **Chrome/Edge/Brave** — drag `claude-companion-v3.crx` onto
  `chrome://extensions`, or unzip `claude-companion-v3.zip` and _Load unpacked_.
- **Firefox** — open `about:debugging` → _This Firefox_ → _Load Temporary
  Add-on_ → pick `claude-companion-v2.xpi`.

## claude-companion CLI — latest build

A local proxy that aggregates free-tier LLM providers behind a localhost `/v1`
endpoint — for use with **Claude Code** (`/v1/messages`), **Codex CLI**
(`/v1/responses`), and **OpenCode** (`/v1/chat/completions`). Store provider
keys locally, pick a model, point your agent at it. Loopback only; keys never
leave your machine except to the providers you configure.

### Downloads

| Platform              | Asset                                                                                                                                                                          |
| --------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| macOS (Apple Silicon) | [cli-claude-companion-aarch64-apple-darwin](https://github.com/hieudoanm/companion.claude.ai/releases/latest/download/cli-claude-companion-aarch64-apple-darwin)               |
| macOS (Intel)         | [cli-claude-companion-x86_64-apple-darwin](https://github.com/hieudoanm/companion.claude.ai/releases/latest/download/cli-claude-companion-x86_64-apple-darwin)                 |
| Linux (x86_64)        | [cli-claude-companion-x86_64-unknown-linux-gnu](https://github.com/hieudoanm/companion.claude.ai/releases/latest/download/cli-claude-companion-x86_64-unknown-linux-gnu)       |
| Linux (ARM64)         | [cli-claude-companion-aarch64-unknown-linux-gnu](https://github.com/hieudoanm/companion.claude.ai/releases/latest/download/cli-claude-companion-aarch64-unknown-linux-gnu)     |
| Windows (x86_64)      | [cli-claude-companion-x86_64-pc-windows-msvc.exe](https://github.com/hieudoanm/companion.claude.ai/releases/latest/download/cli-claude-companion-x86_64-pc-windows-msvc.exe)   |
| Windows (ARM64)       | [cli-claude-companion-aarch64-pc-windows-msvc.exe](https://github.com/hieudoanm/companion.claude.ai/releases/latest/download/cli-claude-companion-aarch64-pc-windows-msvc.exe) |

Or install from the command line (macOS/Linux):

```sh
curl -fsSL https://raw.githubusercontent.com/hieudoanm/companion.claude.ai/master/scripts/install.sh | bash -s -- --cli
```

### Quickstart

```sh
claude-companion keys add groq gsk_...        # add a provider key (see `providers`)
claude-companion serve                        # proxy on http://127.0.0.1:8787
claude-companion setup --agent claude-code    # writes ~/.claude/settings.json
# or: claude-companion setup --agent opencode # writes opencode.json + auth.json
```

`claude-companion doctor` checks keys, catalog, and agent wiring.

### Links

- [Landing site & docs](https://hieudoanm.github.io/companion.claude.ai/)
- [Source](https://github.com/hieudoanm/companion.claude.ai/tree/master/packages/extensions/browsers)
- [Contributing](https://github.com/hieudoanm/companion.claude.ai/blob/master/CONTRIBUTING.md)

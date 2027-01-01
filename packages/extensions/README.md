# packages/extensions — Claude Companion browser extension

`@companion.claude.ai/browser` — browser extension for
[claude.ai](https://claude.ai) showing plan usage (5-hour session and weekly
windows) in a floating widget, fed by the same-origin usage API. TypeScript, MV3
(Chromium) + V2 (Firefox) from one sourcebase, webpack dual build, vitest. See
`browsers/AGENTS.md` for details.

## Features

- **Usage widget** — floating shadow-DOM widget on claude.ai pages showing
  session + weekly usage from the same-origin usage endpoint; no extra
  permissions or remote calls.

## Layout

- `browsers/src/content/index.ts` — content script entry (the only entry; no
  toolbar popup)
- `browsers/src/features/usage-widget/` — `usage.ts` (same-origin API chain),
  `widget.ts` (shadow-DOM floating widget/control panel), `pages.ts` (URL
  predicate)
- `browsers/src/shared/` — `messages.ts` storage constants/types, `logger.ts`
- `browsers/dist/v2` + `dist/v3` — built bundles; `download/v{2,3}` — packaged
  `claude-companion.{zip,xpi,crx}` artifacts (renamed to
  `claude-companion-v{2,3}.{zip,xpi,crx}` for releases)

## Commands

Run inside `browsers/` (install from repo root first):

```bash
pnpm typecheck && pnpm lint:check && pnpm test
pnpm build            # webpack -> dist/v2 + dist/v3
make lint && make zip|xpi|crx   # web-ext lint + package artifacts
```

## Conventions

- Usage data comes only from claude.ai's same-origin API — no backend, no token
  handling, no remote endpoints.
- Widget UI renders inside a shadow root; keep styling self-contained.
- Artifact names `claude-companion-v{2,3}.{zip,xpi,crx}` are a contract shared
  with `scripts/install*.sh` and the landing downloads page.

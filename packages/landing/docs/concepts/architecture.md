---
title: Architecture
order: 20
---

# Architecture

Claude Companion is a small Manifest V3/V2 extension — one content entry, one
same-origin API chain, no build-time framework.

## Entry

| Entry     | Role                                                                                                         |
| --------- | ------------------------------------------------------------------------------------------------------------ |
| `content` | Runs only on claude.ai: fetches usage, mounts the shadow-DOM floating widget, handles refresh/toggle/storage |

There is no toolbar popup and no background service worker doing work — the
content script owns the feature end to end, and the expanded floating widget
exposes the controls in-page.

## Usage API chain (`features/usage-widget/usage.ts`)

```
GET claude.ai/api/organizations
        │  → pick the active org id
        ▼
GET claude.ai/api/organizations/{id}/usage
        │  → { five_hour, seven_day } windows: utilization + resets_at
        ▼
   widget render (percentage, progress bar, countdown)
```

Both calls are **same-origin** — they ride the session cookies claude.ai already
set, so no token handling and no credentials ever leave the page. `usage.ts` is
DOM-free with an injectable `fetchImpl`, which keeps the whole chain
unit-testable under vitest.

## Widget (`features/usage-widget/widget.ts`)

- Renders inside a **shadow root** — immune to claude.ai's CSS, and its styles
  can't leak out. All widget styling lives in a `STYLES` string.
- The collapsed pill summarizes usage; the expanded popup-styled panel shows
  detailed rows, reset times, the enablement toggle, manual refresh, status, and
  usage notes.
- URL gating lives in `pages.ts` — a predicate deciding which claude.ai paths
  get the widget.
- Refresh triggers: 5-minute interval, `visibilitychange` (tab refocus), and the
  in-widget refresh button (`REFRESH_EVENT`).

## Storage (`shared/messages.ts`)

The enabled flag is `storage.sync['enabled']` (default on) and never uses a
string literal outside the shared module. Because there is no popup, disabling
tracking stops API fetching and clears the displayed usage but leaves the
collapsed widget mounted — otherwise there would be no in-page control left to
turn it back on. `storage.onChanged` keeps every claude.ai window in sync.

## Builds

One TypeScript source, webpack dual build: `dist/v3` (MV3) and `dist/v2` (MV2
for legacy Firefox). `make package` emits `download/v{2,3}/claude-companion`
zip/xpi/crx artifacts, which CI renames to the release contract
`claude-companion-v{2,3}.{zip,xpi,crx}`; `make lint` runs `web-ext lint` on both
builds.

## Permissions surface

- Host permissions: `claude.ai` / `*.claude.ai` only.
- APIs used: `storage` only.
- **No external requests** — the only network traffic is the same-origin usage
  API on the claude.ai tab you're already viewing.

---
title: Privacy
order: 21
---

# Privacy

Claude Companion is local-only by design.

## What it does

- Injects a small widget into claude.ai pages you're already viewing.
- Calls claude.ai's **own same-origin endpoints** (`/api/organizations`,
  `/api/organizations/{id}/usage`) using your existing browser session — the
  same requests the claude.ai web app makes for itself.
- Renders percentages and countdowns. Nothing is stored beyond the
  enable/disable flag.

## What it does not do

- **No telemetry, analytics, or tracking** — zero network calls to any host
  other than claude.ai itself.
- **No credential handling** — it never reads cookies, tokens, or API keys; it
  relies on the session claude.ai already established.
- **No scraping of content** — it reads only the usage endpoint's JSON, never
  your conversations, prompts, or files.
- **No broad permissions** — host access is scoped to `claude.ai`/`*.claude.ai`;
  it cannot see or modify any other site.

## Data stored

A single `storage.sync` boolean — `enabled` (default `true`) — so the toggle
persists and syncs across your browsers. There are no caches, databases, or
history files; closing the tab ends all state.

## Why same-origin matters

Because every request stays on `claude.ai`, the extension adds no new trust
surface: Anthropic sees exactly the API calls their own app would make, and no
third party sees anything at all.

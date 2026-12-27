# 06 — API Specification

## Claude usage API (consumed, not owned)

- `GET /api/organizations` — list orgs; each has `uuid`/`id` and `capabilities`.
- `GET /api/organizations/{org}/usage` — returns the window schema; paid plans
  populate `utilization`/`resets_at`, free plans return the all-null template.

## Extension storage contract (`shared/messages.ts`)

- `storage.sync['enabled']` — boolean tracking toggle, default `true`.
- No runtime message contract or background worker is needed: the content script
  owns fetching and the floating widget communicates through a local
  `claude-companion:refresh` DOM event.

## Errors

`UsageError.stage` distinguishes `organizations`, `organization-id`, `usage`,
and `parse`; parse errors embed a shape summary (top-level keys, per-window
inner shape, org capabilities).

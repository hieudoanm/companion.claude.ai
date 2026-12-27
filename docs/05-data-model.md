# 05 — Data Model

- **Usage windows** — `{ utilization, resets_at }` per window key (`five_hour`,
  `seven_day`, `seven_day_opus`, `seven_day_sonnet`, …). Recognized keys are
  mapped to display windows; unknown keys are ignored.
- **Org candidates** — ordered list from `/api/organizations`: `chat`-capable
  org → `lastActiveOrg` cookie → declaration order.
- **`UsageResult`** — discriminated outcome: `data` (windows), `notice`
  (unavailable-for-account message), or `error` (stage: fetch/parse +
  diagnostics).
- **Storage** — `storage.sync` for user settings (e.g. enabled toggle); no
  tokens persisted by the extension.

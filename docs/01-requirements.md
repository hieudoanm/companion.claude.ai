# 01 — Requirements

## Functional requirements

- **FR-1** Fetch usage windows from the Claude usage endpoint and render
  utilization percentages with reset times in an on-page widget.
- **FR-2** Floating pill (`Claude · NN%`) that expands to an in-page panel with
  detailed usage, refresh, tracking toggle, status, and usage notes.
- **FR-3** Multi-org accounts: resolve the org whose `capabilities` include
  `"chat"` (API-console orgs return all-null windows); fall back to the
  `lastActiveOrg` cookie.
- **FR-4** Tolerant parsing: envelope unwrapping (`data`/`usage`/…), field
  aliases (`percent`/`percentage`, `resetsAt`/`reset_at`), alternate window
  names.
- **FR-5** Free accounts (all-null windows) get a graceful notice — "Usage stats
  are not available for this account" — not an error.
- **FR-6** Detailed diagnostics on unexpected shapes (top-level keys, per-window
  inner keys, org capabilities tried) for debugging.
- **FR-7** MV2 (Firefox/legacy) + MV3 (Chromium) builds from one source.
- **FR-8** Landing site with downloads page → GitHub Pages.

## Non-functional requirements

- **NFR-1** Content script + widget use Shadow DOM; no style leakage.
- **NFR-2** `pnpm typecheck`/`lint`/`test`/`build` green; extension
  `make build`/`package` produce both manifests.
- **NFR-3** Read-only API usage; tokens come from the user's own session.

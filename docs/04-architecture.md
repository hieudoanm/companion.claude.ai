# 04 — Architecture

- **`src/features/usage-widget/usage.ts`** — same-origin API client: org
  resolution (capabilities → `lastActiveOrg` cookie → declaration order), fetch,
  envelope unwrapping, tolerant field mapping, `UsageResult` (`data` | `notice`
  | `error` with stage diagnostics).
- **`src/features/usage-widget/widget.ts`** — Shadow-DOM floating pill plus
  popup-styled control panel: detailed usage, enablement, refresh, status, and
  usage notes.
- **`src/features/usage-widget/pages.ts`** — claude.ai URL predicate.
- **`src/shared/messages.ts`** — shared storage key and usage types.
- **`src/content/index.ts`** — the only extension entry: injects the widget on
  claude.ai, owns refresh loop, storage sync, and enabled state.
- **Build** — webpack emits `dist/v2` (MV2) + `dist/v3` (MV3); Makefile packages
  zip/xpi/crx into `download/`.

There is no toolbar popup or background worker. The floating widget is the
control surface, so disabling tracking does not remove the widget — it stops
fetching and leaves the collapsed pill available to re-enable tracking.

---

## Components

| File/dir                              | Responsibility                                 |
| ------------------------------------- | ---------------------------------------------- |
| `src/features/usage-widget/usage.ts`  | Usage API client: org resolution, fetch, parse |
| `src/features/usage-widget/widget.ts` | Shadow-DOM pill + in-page control panel        |
| `src/features/usage-widget/pages.ts`  | claude.ai URL predicate                        |
| `src/shared/messages.ts`              | Storage key + usage types                      |
| `src/content/index.ts`                | Injection, refresh loop, state on claude.ai    |
| `src/shared/logger.ts`                | `[CLAUDE]`-prefixed logger                     |
| `webpack.config.ts`                   | Dual build → `dist/v2` + `dist/v3`             |

## Data flow

```
claude.ai page
  → content/index.ts (refresh timer / visibility / widget event)
  → usage.ts: GET /api/organizations → pick org (chat capability
    → lastActiveOrg cookie → order)
  → GET /api/organizations/{org}/usage
  → unwrap envelope → map windows (aliases tolerated)
  → UsageResult: data | notice | error(+diagnostics)
  → widget.ts renders pill/panel and owns controls
```

## Key decisions

- **Org capability ordering:** `chat`-capable org first because API-console orgs
  return the all-null schema instead of an error.
- **Notice over error:** all-null windows on a recognized schema mean "plan
  doesn't report usage" — surfaced as `notice`, not failure.
- **Diagnostics in errors:** parse failures embed payload shape (keys, inner
  window shape, org capabilities) so API drift is diagnosable without code
  changes.
- **Shadow DOM:** the widget can't be styled/broken by claude.ai CSS.
- **No popup:** the expanded floating widget owns controls in-page; tracking can
  always be re-enabled because the collapsed pill stays mounted.
- **Single webpack source → two manifests:** MV2 and MV3 share all code; only
  manifest wiring differs.

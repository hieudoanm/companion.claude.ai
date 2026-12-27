# 09 — Testing Strategy

- **Unit tests** — `usage.ts` parser/fetch logic is the bulk: fixture payloads
  cover happy path, envelope unwrap, field aliases, multi-org fallback, all-null
  notice, and diagnostic error shapes.
- **DOM tests** — jsdom covers content-script state transitions and widget
  rendering/interactions. Tests live in `__tests__/` folders beside the units
  they cover.
- **Coverage** — vitest uses v8 coverage with 80% thresholds for statements,
  branches, functions, and lines.
- **Acceptance:** `pnpm typecheck && pnpm lint && pnpm test && pnpm build` at
  root; extension `make build` produces `dist/v2` + `dist/v3` and `make package`
  the zip/xpi/crx artifacts.

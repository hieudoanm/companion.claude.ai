# AGENTS.md — packages/extensions/browsers

Claude Companion browser extension. TypeScript, Manifest V3 (Chromium) + V2
(Firefox) from one source, webpack dual build, vitest.

## Structure

- `typescript/src/content/` — content script entry (`index.ts`)
- `typescript/src/features/usage-widget/` — `usage.ts` same-origin API chain,
  `widget.ts` shadow-DOM floating widget, `pages.ts` URL predicate
- `typescript/src/shared/` — `messages.ts` shared constants/types, `logger.ts`
- Unit tests live beside their units in `__tests__/` folders; package-level
  build/release contract tests live in `typescript/src/__tests__/`
- `typescript/dist/v2` + `typescript/dist/v3` — built extension bundles (webpack)
- `download/` — locally packaged `claude-companion.{zip,xpi,crx}` artifacts;
  release asset names are `claude-companion-v{2,3}.{zip,xpi,crx}`

## Commands

Run from `packages/extensions/browsers` (the root Makefile delegates into
`typescript/` and `swift/`):

```bash
make build            # typecheck + webpack -> typescript/dist/v2 + dist/v3
make package          # build + zip/xpi/crx into download/v{2,3}/
make safari           # sync Resources and build the Safari app archive
make web-ext-lint     # web-ext lint both builds
```

Inside `typescript/` the same targets exist plus `make typecheck`,
`make test-coverage`, `make lint-check`, `make format-check` (all `pnpm exec`
delegates); `pnpm typecheck`/`pnpm test`/`pnpm lint:check` also work there.

## Conventions

- Content script + manifests are scoped to `claude.ai` / `www.claude.ai` only —
  do not widen host permissions.
- There is no toolbar popup. Usage details, the enable/disable toggle, and the
  refresh control all live in the floating shadow-DOM widget.
- `typescript/src/features/usage-widget/usage.ts` owns the same-origin API chain (`/api/organizations` →
  `/api/organizations/{id}/usage`). Keep it DOM-free and side-effect-free so
  it stays unit-testable; `fetchImpl` is injectable for tests.
- `typescript/src/features/usage-widget/widget.ts` renders inside a shadow root — never rely on page CSS, and
  keep all widget styling in the `STYLES` string.
- `ENABLED_KEY` and usage types live in `shared/messages.ts`; `REFRESH_EVENT`
  is exported by `typescript/src/features/usage-widget/widget.ts`. Never string-literal cross-module constants.
- The enabled toggle is `storage.sync['enabled']` (default on). The widget
  remains mounted when tracking is disabled so users can re-enable it without
  a toolbar popup.
- The widget refreshes every 5 minutes, on tab visibility change, and on the
  in-widget refresh button (`REFRESH_EVENT`).
- Coverage thresholds are 80% for statements, branches, functions, and lines;
  keep tests in the corresponding `__tests__/` folder.
- Zip artifacts must be removed before recreating them; `zip -r` otherwise
  updates archives in place and can retain deleted files such as old popup
  bundles.

## Validation

`make lint-check`, `make typecheck`, and `make test` clean before committing;
`make package` must compile both variants and package zip/xpi/crx artifacts;
`make web-ext-lint` should have zero web-ext errors (the Firefox data-collection
metadata warning is currently accepted).

# AGENTS.md — packages/extensions/browsers

Claude Companion browser extension. TypeScript, Manifest V3 (Chromium) + V2
(Firefox) from one source, webpack dual build, vitest.

## Structure

- `src/content/` — content script entry (`index.ts`)
- `src/features/usage-widget/` — `usage.ts` same-origin API chain,
  `widget.ts` shadow-DOM floating widget, `pages.ts` URL predicate
- `src/shared/` — `messages.ts` shared constants/types, `logger.ts`
- Unit tests live beside their units in `__tests__/` folders; package-level
  build/release contract tests live in `src/__tests__/`
- `dist/v2` + `dist/v3` — built extension bundles (webpack)
- `download/` — locally packaged `claude-companion.{zip,xpi,crx}` artifacts;
  release asset names are `claude-companion-v{2,3}.{zip,xpi,crx}`

## Commands

```bash
pnpm install          # workspace install from repo root
pnpm typecheck        # tsc --noEmit
pnpm lint:check       # eslint (lint mutates with --fix)
pnpm test             # vitest run --coverage, jsdom, v8 coverage
pnpm build            # lint/format, webpack -> dist/v2 + dist/v3, then `make build`
make lint             # web-ext lint both builds
make zip|xpi|crx      # package artifacts into download/
make safari           # sync Resources and build the Safari app archive
```

## Conventions

- Content script + manifests are scoped to `claude.ai` / `www.claude.ai` only —
  do not widen host permissions.
- There is no toolbar popup. Usage details, the enable/disable toggle, and the
  refresh control all live in the floating shadow-DOM widget.
- `features/usage-widget/usage.ts` owns the same-origin API chain (`/api/organizations` →
  `/api/organizations/{id}/usage`). Keep it DOM-free and side-effect-free so
  it stays unit-testable; `fetchImpl` is injectable for tests.
- `features/usage-widget/widget.ts` renders inside a shadow root — never rely on page CSS, and
  keep all widget styling in the `STYLES` string.
- `ENABLED_KEY` and usage types live in `shared/messages.ts`; `REFRESH_EVENT`
  is exported by `widget.ts`. Never string-literal cross-module constants.
- The enabled toggle is `storage.sync['enabled']` (default on). The widget
  remains mounted when tracking is disabled so users can re-enable it without
  a toolbar popup.
- The widget refreshes every 5 minutes, on tab visibility change, and on the
  in-widget refresh button (`REFRESH_EVENT`).
- Coverage thresholds are 80% for statements, branches, functions, and lines;
  keep tests in the corresponding `__tests__/` folder.
- `pnpm build` must invoke webpack and `make build` directly because pnpm does
  not reliably run `prebuild`/`postbuild` lifecycle scripts.
- Zip artifacts must be removed before recreating them; `zip -r` otherwise
  updates archives in place and can retain deleted files such as old popup
  bundles.

## Validation

`pnpm lint:check`, `pnpm typecheck`, and `pnpm test` clean before committing;
`pnpm build` must compile both manifests and package zip/xpi/crx artifacts;
`make lint` should have zero web-ext errors (the Firefox data-collection
metadata warning is currently accepted).

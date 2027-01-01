# @companion.claude.ai/browser

Claude Companion browser extension — a floating widget on claude.ai that shows
your plan usage (5-hour session and weekly windows) fetched live from the
same-origin usage API.

## Features

- Pill widget pinned to the **top-right** of every claude.ai page
- Click to expand: per-window percentage, progress bar, and reset countdown
- Popup-style control panel in the page: usage details, enable/disable toggle,
  manual refresh, status, and usage notes
- Auto-refresh every 5 minutes + on tab focus; manual refresh in the widget
- Manifest V3 (Chromium) + V2 (Firefox) built from one source
- No tracking, no external requests — same-origin API calls only

## Development

```bash
pnpm install
make build          # webpack → typescript/dist/v2 + dist/v3
make package        # + zip/xpi/crx → download/v{2,3}/
make web-ext-lint   # web-ext lint both builds
make safari         # macOS: package the Swift/Safari wrapper
```

TypeScript package commands inside `typescript/`: `pnpm typecheck`,
`pnpm test` (vitest + v8 coverage; 80% thresholds), `pnpm lint:check`.

Load `typescript/dist/v3` unpacked via `chrome://extensions`, or install the
packaged `.zip` / `.xpi` / `.crx` from `download/`.

# @claudeai/browser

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
pnpm typecheck
pnpm test           # vitest + v8 coverage; 80% thresholds
pnpm build          # → dist/v2 + dist/v3, then packages artifacts
make lint           # web-ext lint both builds
make zip xpi crx    # → download/ artifacts
```

Load `dist/v3` unpacked via `chrome://extensions`, or install the packaged
`.zip` / `.xpi` / `.crx` from `download/`.

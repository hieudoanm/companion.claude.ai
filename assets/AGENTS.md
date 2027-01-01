# AGENTS.md — assets

Rules for working in `assets/`.

## Structure

- `branding/svg/*.svg` — canonical logo/OG sources
- `branding/png/` — generated output (never edit PNGs directly)
- `demo/svg/demo.svg` — animated terminal demo (SMIL `<animate>`)
- `demo/svg/terminal.svg` — its static final frame
- `demo/png/` — generated
- `svg-to-png.sh`, `sync-assets.sh` — regeneration scripts

## Commands

```bash
./assets/svg-to-png.sh            # regenerate PNGs (requires rsvg-convert)
./assets/sync-assets.sh           # copy branding into packages/landing/public/
```

## Conventions

- SVGs are the sources of truth; PNGs are generated — after editing an SVG, run
  `svg-to-png.sh`, and `sync-assets.sh` too if it feeds the landing page.
- Terminal/demo text must match real repo behaviour: `install.sh` fetches
  `claude-companion-v{2,3}.{zip,xpi,crx}` from the `latest` release; the
  extension builds via `pnpm --filter @companion.claude.ai/browser build`.
- Keep the demo dark-terminal aesthetic: `#0b0b0b` background, `#141414` window,
  `#ff8a5c` prompt, `#7dd3a8` success, `#e8834a`/`#b06a45` accent bars, mono
  font stack.
- `og.svg` is 1280x640; `logo.svg` is a 420x420 rounded mark (coral gradient +
  spark) that renders as the site favicon/logo.

## Validation

Regenerated PNGs committed alongside the SVG change; landing page assets in sync
after `sync-assets.sh`.

## Brand mark

- The logo/favicon glyph must come from a **`react-icons/pi` (Phosphor) icon
  SVG** — the same icon set the landing page uses — not a hand-drawn path. Keep
  the existing background/stroke styling when swapping glyphs.

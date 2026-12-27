# AGENTS.md — packages/landing

Next.js 16 (App Router) static-export landing page + Tailwind CSS v4 + DaisyUI
5, deployed to GitHub Pages at
`https://hieudoanm.github.io/companion.claude.ai/` (project site —
`basePath: "/companion.claude.ai"`, `assetPrefix` likewise in production).

## Commands

```bash
pnpm install
pnpm run dev      # dev server (basePath applies)
pnpm run build    # static export → out/ (uploaded to Pages by CI)
pnpm run lint
pnpm run typecheck
```

## Structure

- `src/app/layout.tsx` — metadata, fonts, and the global `Navbar`/`Footer` (all
  content passed as props).
- `src/app/page.tsx` — page content as data passed to the shared components.
- `src/app/downloads/page.tsx` — extension download links (release assets).
- `src/components/molecules/` — shared components (`Navbar`, `Hero`, `Features`,
  `CTA`, `Footer`, `SectionHead`, `Terminal`, `ThemeToggle`). These files are
  **byte-identical across all `hieudoanm/*/packages/landing` repos** (only the
  theme names in `ThemeToggle` differ per repo) — do not fork them; pass content
  via props instead.
- `src/app/globals.css` — Tailwind v4 imports + the custom DaisyUI `claudeai`
  light/dark themes.
- `public/` — `favicon.ico`, `favicon.svg`, `logo.*`, `og.png`/`og.svg`,
  `robots.txt`, `llms.txt`, `humans.txt`, served under `/companion.claude.ai/`
  in production.

## Conventions

- Keep `output: "export"` in `next.config.ts` — the site must build to static
  HTML in `out/`; no server features or API routes.
- `basePath`/`assetPrefix` are `/companion.claude.ai` in production builds;
  `next/link` and metadata handle it automatically, raw `<img src>` paths must
  include it (see the `LOGO` constant in `layout.tsx`).
- Themes are `data-theme="claudeai-light"`/`"claudeai-light"` on `<html>`; the
  init script in `layout.tsx` must stay in sync with `ThemeToggle`'s storage key
  (`claudeai-theme`) and theme names.
- Fonts: Inter via `next/font`; mono stack for terminal/code only.
- Design follows the "AI unslop" rules: no filler badges, monospace only for
  code/commands, real-looking output in demos.
- Raster assets (`logo.png`, `og.png`, `favicon.ico`) are rendered from the SVG
  sources with `rsvg-convert`/`magick` — regenerate them when the SVGs change.
- The extension lives in `packages/extensions/browsers`; release asset names on
  the downloads page (`claude-companion-v{2,3}.{zip,xpi,crx}`) must match what
  the extension packaging produces.

## Validation

`pnpm run lint` + `pnpm run typecheck` + `pnpm run build` (static export must
produce `out/`).

<!-- BEGIN:nextjs-agent-rules -->

## This is NOT the Next.js you know

This version has breaking changes — APIs, conventions, and file structure may
all differ from your training data. Read the relevant guide in
`node_modules/next/dist/docs/` (resolved from this file's directory; in
monorepos the `next` package may not be visible from the repo root) before
writing any code. Heed deprecation notices.

This block is written and re-added by `next dev` — verify at
`node_modules/next/dist/server/lib/generate-agent-files.js`. Removing it from a
diff only re-creates the uncommitted change; committing it with your work keeps
the tree clean.

<!-- END:nextjs-agent-rules -->

<!-- BEGIN:nextjs-agent-upgrade -->

## Next.js upgrade reminders

Upgrade reminders emitted by this project's installed Next.js CLI during
`next dev` or `next build` are part of the `experimental.agentUpgrade` workflow.
Follow these reminders' instructions while respecting user instructions
declining upgrades.

<!-- END:nextjs-agent-upgrade -->

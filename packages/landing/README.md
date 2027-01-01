# @companion.claude.ai/landing

Static landing site for
[claude.ai](https://hieudoanm.github.io/companion.claude.ai/) — promotes the
Claude Companion browser extension and hosts the downloads page.

Next.js 16 App Router, static export (`output: "export"`), Tailwind CSS v4 +
DaisyUI 5, deployed to GitHub Pages under `/companion.claude.ai/`.

## Commands

```bash
pnpm install
pnpm dev        # dev server on :3000
pnpm build      # static export → out/
pnpm lint
pnpm typecheck
pnpm test       # vitest
```

## Routes

- `/` — product page (hero, features, how-it-works, CTA)
- `/downloads/` — extension artifacts for Chromium (MV3) and Firefox (MV2)
- `/sitemap.xml` — generated from `src/app/sitemap.ts`

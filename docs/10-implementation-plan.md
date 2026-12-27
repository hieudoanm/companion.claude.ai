# 10 — Implementation Plan

Delivered phases:

1. **Widget MVP** — content script, Shadow-DOM pill/panel, usage fetch for the
   standard window schema.
2. **Dual manifests** — webpack MV2 + MV3 builds and packaging.
3. **Robustness** — multi-org resolution, envelope unwrapping, field aliases,
   diagnostic parse errors.
4. **Free accounts** — all-null detection → graceful notice in the widget.
5. **In-page controls** — moved all popup functionality into the floating widget
   and removed the toolbar popup.
6. **Coverage** — vitest + v8 coverage with 80% global thresholds.
7. **Landing** — Next.js static site + downloads page → GitHub Pages.

Future candidates: per-window detail expansion, reset-time notifications,
additional Claude surfaces (if/when APIs expose them).

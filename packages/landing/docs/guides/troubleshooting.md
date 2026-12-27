---
title: Troubleshooting
order: 12
---

# Troubleshooting

## The widget doesn't appear

- **Wrong site** — the content script only runs on `claude.ai` / `*.claude.ai`.
  The pill won't show on other sites.
- **Not signed in** — usage comes from claude.ai's own API, which requires an
  active session. Sign in first, then reload.
- **Page needs a reload** — content scripts inject at page load; refresh
  claude.ai after installing or updating.
- **Browser mismatch** — load the build for your browser (`dist/v3` for MV3
  browsers, `dist/v2` for legacy).

## The widget says tracking is off

Expand the pill and turn on **Enable usage tracking**. The widget intentionally
stays mounted while tracking is disabled — there is no toolbar popup, so the
in-page control is the way to turn it back on.

## The widget shows stale or wrong numbers

- Expand the widget and click **Refresh usage** — this forces a new API fetch.
- Automatic refresh runs every 5 minutes and on tab refocus; if the tab stayed
  in the background the whole time, numbers can lag.
- If percentages look wrong after a plan change, hit refresh — the widget reads
  whatever the current session's usage endpoint returns.

## The widget overlaps page content

The pill is pinned top-right and expands downward. If it covers something you
need, collapse it to the pill — it stays out of the way. There is no position
setting; the widget is intentionally fixed so it never fights claude.ai's
layout.

## The widget shows an error

The widget calls claude.ai's same-origin endpoints (`/api/organizations` →
`/api/organizations/{id}/usage`). Errors usually mean:

- the claude.ai tab isn't signed in,
- the session expired — reload claude.ai and sign in again,
- Claude changed their internal API — check for an extension update.

## Firefox temporary add-on disappeared

`about:debugging` temporary add-ons are removed on browser restart — that's
browser policy, not a bug. Install the `.xpi` for a permanent MV3 add-on.

## Still stuck?

Open the page console on claude.ai for content-script logs. The extension ships
a tagged logger — errors there usually name the failing step (org lookup vs
usage fetch).

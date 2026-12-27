---
title: Quickstart
order: 1
---

# Quickstart

## Install the extension

Grab a package from the
[downloads](https://hieudoanm.github.io/companion.claude.ai/downloads/) page, or
run the install script:

```sh
curl -fsSL https://raw.githubusercontent.com/hieudoanm/companion.claude.ai/master/scripts/install.sh | bash
```

The script detects your browser and installs the right build — Chromium MV3
(`.zip`/`.crx`), Firefox MV3 (`.xpi`), or legacy MV2.

## See your usage

1. Open [claude.ai](https://claude.ai) and sign in.
2. A small pill widget appears pinned to the **top-right** of the page, showing
   your current usage at a glance.
3. Click the pill to expand it — per-window percentage, progress bar, reset
   countdown, refresh, and tracking toggle.

The widget refreshes automatically every 5 minutes and whenever you refocus the
tab. Click **Refresh usage** inside the expanded widget to force an update.

## Turn it off

Expand the widget and uncheck **Enable usage tracking**. Fetching stops and the
pill changes to `Claude · off`; it stays visible so you can turn tracking back
on. The setting syncs via `storage.sync`.

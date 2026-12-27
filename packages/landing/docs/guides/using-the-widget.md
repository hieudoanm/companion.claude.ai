---
title: Using the widget
order: 10
---

# Using the widget

## The pill

A compact pill pinned to the **top-right** of every claude.ai page shows your
usage at a glance — enough to know whether you're close to a limit without
opening anything.

## Expanded view

Click the pill to expand the popup-styled control panel. You get, per window:

- **Percentage used** for the 5-hour session window and the weekly window
- A **progress bar** filling as you consume quota
- A **reset countdown** — when each window rolls over

The panel also includes the enablement toggle, manual refresh button, status
line, and a short "How it works" card. Click the pill again to shrink it back.

## Refreshing

Usage updates happen automatically:

- every **5 minutes** while the tab is open,
- when you **refocus the tab** (visibility change), and
- on demand via **Refresh usage** inside the expanded widget.

## Enable / disable

The **Enable usage tracking** toggle lives inside the expanded widget. Turning
it off stops API refreshes and clears the displayed usage; the collapsed pill
remains as `Claude · off` so you can turn tracking back on without a toolbar
popup. The flag lives in `storage.sync`, so it persists and syncs across your
browsers, and `storage.onChanged` applies it to every open claude.ai window.

## Where it appears

The widget mounts on claude.ai pages matched by the content script's URL
predicate — chat, projects, and settings surfaces. It renders inside a **shadow
root**, so claude.ai's own CSS can't restyle or break it, and the widget's
styles can't leak into the page either.

---
title: Installation
order: 2
---

# Installation

Claude Companion ships two manifest builds from the same source: **MV3** for
modern browsers and **MV2** for legacy Firefox.

## Install script (recommended)

```sh
curl -fsSL https://raw.githubusercontent.com/hieudoanm/companion.claude.ai/master/scripts/install.sh | bash
```

Flags: `--chrome`, `--firefox`, `--legacy`, `--all`, and an optional destination
directory. The script downloads the matching artifact from the
[latest release](https://github.com/hieudoanm/companion.claude.ai/releases/latest).

## Chromium (Chrome, Edge, Brave…)

- **`.crx`** — drag onto `chrome://extensions` (Developer mode on), or
- **`.zip`** — `chrome://extensions` → Developer mode → **Load unpacked** →
  select the unzipped folder.

## Firefox

- **`.xpi`** — open the file; Firefox installs it directly (recommended, MV3,
  requires Firefox ≥ 109).
- **`.zip` (MV2)** — `about:debugging` → **This Firefox** → **Load Temporary
  Add-on** → pick `manifest.json` inside the unzipped folder.

For permanent MV2 installation see
[how to install manually](../guides/how-to-install-manually.md).

## Building from source

```sh
git clone https://github.com/hieudoanm/companion.claude.ai
cd companion.claude.ai/packages/extensions/browsers
pnpm install && pnpm build    # produces dist/v2 + dist/v3
```

Load `dist/v3` (Chromium/Firefox MV3) or `dist/v2` (legacy) unpacked as above.
`make package` produces the `.zip`/`.xpi`/`.crx` artifacts.

#!/usr/bin/env bash
set -euo pipefail

BASE_URL="https://github.com/hieudoanm/companion.claude.ai/releases/latest/download"

# Release asset names (produced by CI from the Makefile output):
#   claude-companion-v{2,3}.{zip,xpi,crx}
#   cli-claude-companion-<target-triple>[.exe]
ZIP_V3="$BASE_URL/claude-companion-v3.zip"
XPI_V3="$BASE_URL/claude-companion-v3.xpi"
ZIP_V2="$BASE_URL/claude-companion-v2.zip"

ts() { date '+%Y-%m-%dT%H:%M:%S%z'; }

log()   { printf '[%s] [INFO ] %s\n' "$(ts)" "$*"; }
warn()  { printf '[%s] [WARN ] %s\n' "$(ts)" "$*" >&2; }
error() { printf '[%s] [ERROR] %s\n' "$(ts)" "$*" >&2; }
die()   { error "$*"; exit 1; }

usage() {
  cat <<'EOF'
Usage: install.sh [--chrome|--firefox|--legacy|--cli|--all] [DEST]

  --chrome     Download and unpack the MV3 extension
               (claude-companion-v3.zip) for
               Chrome/Edge/Chromium (default)
  --firefox    Download the MV3 extension (.xpi) for Firefox ≥ 109
  --legacy     Download the MV2 extension (.zip) for older browsers
               without Manifest V3 support
  --cli        Download the claude-companion CLI binary for this
               OS/arch and install it to DEST (default ~/.local/bin)
  --all        Install both --chrome and --firefox

DEST is the extension directory for --chrome/--legacy, the download
directory for --firefox, or the binary directory for --cli.
EOF
  exit "${1:-0}"
}

# --- Parse arguments -------------------------------------------------------
MODE=chrome
DEST=""
INSTALL_ALL=0
for arg in "$@"; do
  case "$arg" in
    --chrome)  MODE=chrome; INSTALL_ALL=0 ;;
    --firefox) MODE=firefox; INSTALL_ALL=0 ;;
    --legacy)  MODE=legacy; INSTALL_ALL=0 ;;
    --cli)     MODE=cli; INSTALL_ALL=0 ;;
    --all)     INSTALL_ALL=1 ;;
    -h|--help) usage 0 ;;
    --*)       die "Unknown flag: $arg" ;;
    *)         [ -z "$DEST" ] && DEST="$arg" || die "Unexpected argument: $arg" ;;
  esac
done

log "Detected OS: $(uname -s) ($(uname -m))"

download() { # url dest
  log "Downloading $1"
  curl -fsSL --retry 3 --retry-delay 2 "$1" -o "$2"
  log "Downloaded $(wc -c < "$2" | tr -d ' ') bytes"
}

# --- Chrome/Edge/Chromium (MV3 .zip, unpacked) ------------------------------
install_chrome() {
  local dir="$DEST"
  [ -z "$dir" ] && dir="$HOME/.local/share/claude.ai/chrome-extension"
  mkdir -p "$dir"
  local tmp
  tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' EXIT
  download "$ZIP_V3" "$tmp/claude-companion-v3.zip"
  unzip -q -o "$tmp/claude-companion-v3.zip" -d "$dir"
  log "Unpacked extension to $dir"
  cat <<EOF

Next steps (Chrome/Edge/Chromium):
  1. Open chrome://extensions (or edge://extensions, brave://extensions)
  2. Enable "Developer mode"
  3. Click "Load unpacked" and pick:
       $dir
EOF
}

# --- Firefox (MV3 .xpi) -----------------------------------------------------
install_firefox() {
  local dir="$DEST"
  [ -z "$dir" ] && dir="$HOME/Downloads"
  mkdir -p "$dir"
  download "$XPI_V3" "$dir/claude-companion-v3.xpi"
  cat <<EOF

Next steps (Firefox ≥ 109):
  1. Open about:debugging#/runtime/this-firefox
  2. Click "Load Temporary Add-on…" and pick:
       $dir/claude-companion-v3.xpi
  For a permanent install, the .xpi must be signed — self-hosted unsigned
  extensions are not accepted by release Firefox.
EOF
}

# --- Legacy browsers (MV2 .zip, unpacked) ------------------------------------
install_legacy() {
  local dir="$DEST"
  [ -z "$dir" ] && dir="$HOME/.local/share/claude.ai/legacy-extension"
  mkdir -p "$dir"
  local tmp
  tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' EXIT
  download "$ZIP_V2" "$tmp/claude-companion-v2.zip"
  unzip -q -o "$tmp/claude-companion-v2.zip" -d "$dir"
  log "Unpacked MV2 extension to $dir"
  cat <<EOF

Next steps (legacy Chromium browsers):
  1. Open chrome://extensions (or edge://extensions, brave://extensions)
  2. Enable "Developer mode"
  3. Click "Load unpacked" and pick:
       $dir
EOF
}

# --- claude-companion CLI ----------------------------------------------------
cli_asset() {
  case "$(uname -s)" in
    Darwin)
      case "$(uname -m)" in
        arm64)  echo "cli-claude-companion-aarch64-apple-darwin" ;;
        x86_64) echo "cli-claude-companion-x86_64-apple-darwin" ;;
        *)      return 1 ;;
      esac ;;
    Linux)
      case "$(uname -m)" in
        x86_64) echo "cli-claude-companion-x86_64-unknown-linux-gnu" ;;
        arm64|aarch64) echo "cli-claude-companion-aarch64-unknown-linux-gnu" ;;
        *)      return 1 ;;
      esac ;;
    *) return 1 ;;
  esac
}

install_cli() {
  local asset
  asset="$(cli_asset)" || die "No prebuilt CLI for $(uname -s) $(uname -m) — \
download manually from ${BASE_URL}/ or build from source (crates/claude-companion-cli)."
  local dir="$DEST"
  [ -z "$dir" ] && dir="$HOME/.local/bin"
  mkdir -p "$dir"
  local tmp
  tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' EXIT
  download "$BASE_URL/$asset" "$tmp/claude-companion"
  install -m 0755 "$tmp/claude-companion" "$dir/claude-companion"
  log "Installed $dir/claude-companion"
  case ":$PATH:" in
    *":$dir:"*) ;;
    *) warn "$dir is not on PATH — add it or invoke $dir/claude-companion directly" ;;
  esac
  cat <<EOF

Next steps:
  1. claude-companion keys add <provider> <api-key>   # e.g. groq, google
  2. claude-companion serve                            # proxy on :8787
  3. claude-companion setup --agent claude-code        # or --agent codex|opencode
EOF
}

# --- Dispatch ---------------------------------------------------------------
if [[ "$INSTALL_ALL" -eq 1 ]]; then
  install_chrome
  install_firefox
else
  case "$MODE" in
    chrome)  install_chrome ;;
    firefox) install_firefox ;;
    legacy)  install_legacy ;;
    cli)     install_cli ;;
  esac
fi

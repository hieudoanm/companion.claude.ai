#!/usr/bin/env bash
#
# install-local.sh — Build (if needed) and install the claude.ai browser
# extension from this checkout.
#
# Unlike install.sh (which downloads a prebuilt release), this script always
# installs artifacts produced by the local working tree, making it suitable
# for development and testing local changes.
#
# Usage:
#   ./scripts/install-local.sh [--chrome|--firefox|--legacy|--all] [DEST]
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BROWSER_DIR="$REPO_ROOT/packages/extensions/browsers"

ts() { date '+%Y-%m-%dT%H:%M:%S%z'; }

log()   { printf '[%s] [INFO ] %s\n' "$(ts)" "$*"; }
warn()  { printf '[%s] [WARN ] %s\n' "$(ts)" "$*" >&2; }
error() { printf '[%s] [ERROR] %s\n' "$(ts)" "$*" >&2; }
die()   { error "$*"; exit 1; }

usage() {
  cat <<'EOF'
Usage: install-local.sh [--chrome|--firefox|--legacy|--cli|--all] [DEST]

  --chrome     Build the MV3 extension and unpack
               download/v3/claude-companion.zip for
               Chrome/Edge/Chromium (default)
  --firefox    Build the MV3 extension and install
               download/v3/claude-companion.xpi for Firefox ≥ 109
  --legacy     Build the MV2 extension and unpack
               download/v2/claude-companion.zip for older browsers
  --cli        Build the claude-companion CLI (cargo release) and
               install it to DEST (default ~/.local/bin)
  --all        Build and install both --chrome and --firefox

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

# --- Build the extension ----------------------------------------------------
build_extension() {
  command -v pnpm >/dev/null 2>&1 || die "pnpm not found; install pnpm 12+"
  command -v make >/dev/null 2>&1 || die "make not found"
  log "Installing workspace dependencies (if needed)"
  (cd "$REPO_ROOT" && pnpm install --frozen-lockfile)
  log "Building extension package (webpack + dist + artifacts)"
  # Add the package's node_modules/.bin to PATH so make can find tsc, webpack, etc.
  (cd "$BROWSER_DIR" && PATH="$BROWSER_DIR/typescript/node_modules/.bin:$PATH" make package)
  local xpi_v3="$BROWSER_DIR/download/v3/claude-companion.xpi"
  local zip_v3="$BROWSER_DIR/download/v3/claude-companion.zip"
  local zip_v2="$BROWSER_DIR/download/v2/claude-companion.zip"
  [[ -f "$xpi_v3" ]] || die "Expected $xpi_v3 after make package"
  [[ -f "$zip_v3" ]] || die "Expected $zip_v3 after make package"
  [[ -f "$zip_v2" ]] || die "Expected $zip_v2 after make package"
}

# --- Chrome/Edge/Chromium (MV3 .zip, unpacked) ------------------------------
install_chrome() {
  build_extension
  local dir="$DEST"
  [ -z "$dir" ] && dir="$HOME/.local/share/claude.ai/chrome-extension"
  mkdir -p "$dir"
  unzip -q -o "$BROWSER_DIR/download/v3/claude-companion.zip" -d "$dir"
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
  build_extension
  local dir="$DEST"
  [ -z "$dir" ] && dir="$HOME/Downloads"
  mkdir -p "$dir"
  cp "$BROWSER_DIR/download/v3/claude-companion.xpi" \
    "$dir/claude-companion-v3.xpi"
  log "Installed $dir/claude-companion-v3.xpi"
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
  build_extension
  local dir="$DEST"
  [ -z "$dir" ] && dir="$HOME/.local/share/claude.ai/legacy-extension"
  mkdir -p "$dir"
  unzip -q -o "$BROWSER_DIR/download/v2/claude-companion.zip" -d "$dir"
  log "Unpacked MV2 extension to $dir"
  cat <<EOF

Next steps (legacy Chromium browsers):
  1. Open chrome://extensions (or edge://extensions, brave://extensions)
  2. Enable "Developer mode"
  3. Click "Load unpacked" and pick:
       $dir
EOF
}

# --- claude-companion CLI (build from source) ---------------------------------
build_cli() {
  command -v cargo >/dev/null 2>&1 || die "cargo not found; install the Rust toolchain"
  log "Building claude-companion CLI (cargo build --release)"
  (cd "$REPO_ROOT" && cargo build --release -p claude-companion-cli)
  local bin="$REPO_ROOT/target/release/claude-companion"
  [[ -f "$bin" ]] || die "Expected $bin after cargo build"
}

install_cli() {
  build_cli
  local dir="$DEST"
  [ -z "$dir" ] && dir="$HOME/.local/bin"
  mkdir -p "$dir"
  install -m 0755 "$REPO_ROOT/target/release/claude-companion" \
    "$dir/claude-companion"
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

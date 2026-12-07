#!/usr/bin/env bash
# Claude Companion — one-command start.
#
# Builds the release binary, imports provider keys from env vars, starts the
# proxy on :8787, verifies it, and wires up an agent (opencode, claude-code, or codex).
# The server keeps running in the background after the script exits.
#
# Usage:
#   ./scripts/start.sh [--port 8787] [--agent opencode|claude-code|codex] [--no-setup] [--no-build]
#
# Env keys are picked up automatically (GEMINI_API_KEY, GROQ_API_KEY, ...).
# Add keys afterwards with `claude-companion keys add <provider> <key>` —
# upstream providers currently require a (free) key.

set -euo pipefail

PORT=8787
AGENT=opencode
SETUP=1
BUILD=1

while [ $# -gt 0 ]; do
  case "$1" in
    --port) PORT="$2"; shift 2 ;;
    --agent) AGENT="$2"; shift 2 ;;
    --no-setup) SETUP=0; shift ;;
    --no-build) BUILD=0; shift ;;
    -h|--help) sed -n '2,13p' "$0"; exit 0 ;;
    *) echo "unknown arg: $1" >&2; exit 2 ;;
  esac
done

case "$AGENT" in
  opencode|open-code|claude|claude-code|codex) ;;
  *) echo "unknown --agent '$AGENT' (expected opencode, claude-code, or codex)" >&2; exit 2 ;;
esac

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
BIN="$ROOT/target/release/claude-companion"
LOG="${TMPDIR:-/tmp}/claude-companion.log"
PIDFILE="${TMPDIR:-/tmp}/claude-companion.pid"
URL="http://127.0.0.1:${PORT}"

echo "==> building claude-companion (release)"
if [ "$BUILD" = 1 ]; then
  cargo build --release -p claude-companion-cli
fi

if curl -sf "$URL/health" >/dev/null 2>&1; then
  echo "==> server already running on $URL"
else
  echo "==> importing provider keys from env"
  "$BIN" keys import-env || true

  echo "==> starting proxy on $URL (log: $LOG)"
  nohup "$BIN" serve --port "$PORT" >"$LOG" 2>&1 &
  echo $! >"$PIDFILE"

  for _ in $(seq 1 30); do
    curl -sf "$URL/health" >/dev/null 2>&1 && break
    sleep 1
  done
  curl -sf "$URL/health" >/dev/null || {
    echo "error: server did not come up — see $LOG" >&2
    exit 1
  }
fi

echo "==> verifying /v1/models"
MODELS_JSON=$(curl -sf "$URL/v1/models")
MODELS=$(echo "$MODELS_JSON" | python3 -c 'import json,sys; print(len(json.load(sys.stdin)["data"]))' 2>/dev/null || echo "?")
echo "    $MODELS model(s) in catalog"

echo "==> smoke test: chat completion"
# Try up to 3 catalog models — needs at least one configured provider key.
SMOKE_OK=0
for SMOKE_MODEL in $(echo "$MODELS_JSON" | python3 -c '
import json, sys
ids = [m["id"] for m in json.load(sys.stdin)["data"]]
# Prefer models that look like chat LLMs over media/embedding endpoints.
chat = [i for i in ids if not any(k in i for k in ("image", "embed", "tts", "whisper", "flux", "sdxl"))]
print("\n".join((chat or ids)[:3]))
' 2>/dev/null); do
  [ -z "$SMOKE_MODEL" ] && continue
  if curl -sf --max-time 30 "$URL/v1/chat/completions" \
      -H 'Content-Type: application/json' \
      -d "{\"model\":\"$SMOKE_MODEL\",\"messages\":[{\"role\":\"user\",\"content\":\"say ok\"}],\"max_tokens\":8}" \
      | grep -q '"object"'; then
    echo "    ok ($SMOKE_MODEL)"
    SMOKE_OK=1
    break
  fi
done
[ "$SMOKE_OK" = 0 ] && echo "    no model responded — add a key: claude-companion keys add <provider> <key>"

if [ "$SETUP" = 1 ]; then
  echo "==> wiring up $AGENT"
  "$BIN" setup --agent "$AGENT" || echo "    setup failed — run \`$BIN setup --agent $AGENT\` manually"
fi

echo
echo "Claude Companion is running → $URL/v1"
echo "  Anthropic API:  $URL/v1/messages (claude-code)"
echo "  Responses API:  $URL/v1/responses (codex)"
echo "  Chat API:       $URL/v1/chat/completions (opencode)"
echo "  logs:   tail -f $LOG"
echo "  stop:   kill \$(cat $PIDFILE)"

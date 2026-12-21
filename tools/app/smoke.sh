#!/bin/sh
# Start the tray app with an empty config folder and make sure it is still running a few seconds later.
# With no user map and no permissions the app goes up to the setup page and stops there: it never
# listens to keys. A broken bundle (missing code, bad signature, a crash at start) fails here.
# Usage: tools/app/smoke.sh <path-to-daw-shortcut-mapper-binary>
set -eu
BIN="${1:?usage: smoke.sh <binary>}"
HOME_DIR="$(mktemp -d)"
SHORTCUT_MAPPER_HOME="$HOME_DIR" "$BIN" >"$HOME_DIR/out.log" 2>&1 &
PID=$!
STATUS=0
sleep "${SMOKE_SECONDS:-6}"
if kill -0 "$PID" 2>/dev/null; then
  echo "smoke: the app is still running after ${SMOKE_SECONDS:-6} seconds"
else
  echo "smoke: the app stopped early"
  cat "$HOME_DIR/out.log"
  STATUS=1
fi
kill "$PID" 2>/dev/null || true
wait "$PID" 2>/dev/null || true
rm -rf "$HOME_DIR"
exit "$STATUS"

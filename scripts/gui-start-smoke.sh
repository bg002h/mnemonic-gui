#!/usr/bin/env bash
# Start-up smoke test: the GUI binary must open a top-level window.
#
# usage (needs an X server, e.g. under Xvfb):
#   xvfb-run -a scripts/gui-start-smoke.sh <path/to/mnemonic-gui>
#
# Passes when a window whose name contains "mnemonic" appears within 30 s
# (`xwininfo`, from x11-utils), then stops the GUI. Fails, printing the GUI's
# output, if the process exits first or no window appears. A build that
# compiles but cannot open a window (the static musl builds: "Dynamic loading
# not supported") fails here instead of shipping.
set -u
bin=${1:?usage: gui-start-smoke.sh <mnemonic-gui binary>}
[ -x "$bin" ] || { echo "smoke: not an executable: $bin" >&2; exit 2; }
command -v xwininfo > /dev/null || { echo "smoke: xwininfo is not installed (x11-utils)" >&2; exit 2; }
[ -n "${DISPLAY:-}" ] || { echo "smoke: DISPLAY is not set (run under xvfb-run)" >&2; exit 2; }

log=$(mktemp)
trap 'rm -f "$log"' EXIT
"$bin" > "$log" 2>&1 &
pid=$!
for i in $(seq 1 30); do
  sleep 1
  if ! kill -0 "$pid" 2> /dev/null; then
    wait "$pid"; rc=$?
    echo "smoke: FAIL: $bin exited (status $rc) before opening a window:" >&2
    cat "$log" >&2
    exit 1
  fi
  if xwininfo -root -tree | grep -qi 'mnemonic'; then
    echo "smoke: window open after ${i}s:"
    xwininfo -root -tree | grep -i 'mnemonic'
    kill "$pid"; wait "$pid" 2> /dev/null
    exit 0
  fi
done
echo "smoke: FAIL: no window after 30s; output so far:" >&2
cat "$log" >&2
kill "$pid"; wait "$pid" 2> /dev/null
exit 1

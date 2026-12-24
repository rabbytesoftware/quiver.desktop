#!/usr/bin/env bash
# Brings up the virtual X display, a window manager, VNC, and noVNC's
# websocket bridge, then execs whatever the container was told to run (the
# scenario driver script, or an interactive shell for manual poking), so the
# real driving work happens as the container's own foreground process rather
# than racing it in the background. Adapted from Crowbar's docker/dev-linux
# start.sh.
set -euo pipefail

READY="$(mktemp -u)"
mkfifo "$READY"
exec 7<>"$READY"

wait_ready() {
    if ! read -r -t 30 _ <&7; then
        echo "[start.sh] $1 did not come up on ${DISPLAY}" >&2
        exit 1
    fi
}

echo "[start.sh] launching Xvfb on ${DISPLAY} (${RESOLUTION})"
Xvfb "${DISPLAY}" -screen 0 "${RESOLUTION}" -nolisten tcp -displayfd 7 &
XVFB_PID=$!
trap 'kill "$XVFB_PID" 2>/dev/null || true' EXIT
wait_ready Xvfb

echo "[start.sh] starting openbox (a window manager is needed or captures are black)"
dbus-launch --exit-with-session openbox --startup "sh -c 'echo ready >$READY'" &
wait_ready openbox
rm "$READY"

echo "[start.sh] starting x11vnc on port ${VNC_PORT}"
X11VNC_ARGS=(-display "${DISPLAY}" -forever -shared -rfbport "${VNC_PORT}" -nolookup -noxdamage)
if [ -n "${VNC_PASSWORD:-}" ]; then
    X11VNC_ARGS+=(-passwd "${VNC_PASSWORD}")
else
    echo "[start.sh] VNC_PASSWORD not set -- running with no VNC auth (dev-only; keep this port off any untrusted network)"
    X11VNC_ARGS+=(-nopw)
fi
x11vnc "${X11VNC_ARGS[@]}" &

echo "[start.sh] starting noVNC/websockify on port ${NOVNC_PORT} -> 127.0.0.1:${VNC_PORT}"
websockify --web /opt/novnc "${NOVNC_PORT}" "127.0.0.1:${VNC_PORT}" &

if [ "$#" -eq 0 ]; then
    echo "[start.sh] no command given, keeping the box up (VNC at :${NOVNC_PORT})"
    wait -n
else
    echo "[start.sh] running: $*"
    "$@"
fi

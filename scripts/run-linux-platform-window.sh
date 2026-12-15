#!/usr/bin/env bash
set -euo pipefail

backend=$1
shift
case "$backend" in
  wayland|x11) ;;
  *) echo "Expected wayland or x11" >&2; exit 2 ;;
esac

export XDG_RUNTIME_DIR
XDG_RUNTIME_DIR="$(mktemp -d)"
weston_pid=
cleanup() {
  if [[ -n "$weston_pid" ]]; then
    kill "$weston_pid" 2>/dev/null || true
    wait "$weston_pid" 2>/dev/null || true
    cat "$XDG_RUNTIME_DIR/weston.log"
  fi
  rm -r -- "$XDG_RUNTIME_DIR"
}
trap cleanup EXIT

command=(cargo test -p rustui --test linux_platform --locked --offline "$@" -- --ignored)
case "$backend" in
  wayland)
    weston --backend=x11-backend.so --renderer=pixman --socket=rustui-wayland --idle-time=0 --log="$XDG_RUNTIME_DIR/weston.log" &
    weston_pid=$!
    for attempt in {1..50}; do
      if [[ -S "$XDG_RUNTIME_DIR/rustui-wayland" ]]; then break; fi
      sleep 0.2
    done
    test -S "$XDG_RUNTIME_DIR/rustui-wayland"
    env -u DISPLAY WAYLAND_DISPLAY=rustui-wayland timeout 900 "${command[@]}"
    ;;
  x11)
    env -u WAYLAND_DISPLAY xvfb-run -a timeout 900 "${command[@]}"
    ;;
esac

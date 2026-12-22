#!/usr/bin/env bash
set -euo pipefail

if command -v pulseaudio >/dev/null; then
  pulseaudio --start --exit-idle-time=-1 2>/dev/null || true
fi

exec /usr/local/bin/cosmium serve

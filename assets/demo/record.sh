#!/usr/bin/env bash
# Build release bins and regenerate assets/demo/nexus-alpha.{gif,mp4}.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"

export PATH="${PATH}:$(go env GOPATH 2>/dev/null)/bin:${HOME}/go/bin:${HOME}/bin"

if ! command -v vhs >/dev/null; then
  echo "vhs not found. Install: go install github.com/charmbracelet/vhs@latest" >&2
  exit 1
fi
if ! command -v expect >/dev/null; then
  echo "expect not found (package: expect)" >&2
  exit 1
fi
if ! command -v ttyd >/dev/null; then
  echo "ttyd not found (required by vhs). Example:" >&2
  echo "  curl -sL https://github.com/tsl0922/ttyd/releases/download/1.7.7/ttyd.x86_64 -o \"\$HOME/bin/ttyd\" && chmod +x \"\$HOME/bin/ttyd\"" >&2
  exit 1
fi

echo "building release bins…"
cargo build --release -p living-world -p nexus-cli --locked

chmod +x assets/demo/run-session.sh assets/demo/record.sh

# Smoke the session once outside VHS so failures are obvious.
echo "smoke-running demo session…"
NEXUS_BIND="127.0.0.1:17420" ./assets/demo/run-session.sh >/tmp/nexus-demo-smoke.txt
if ! grep -q "shelter build complete\|Shelter\|shelter" /tmp/nexus-demo-smoke.txt; then
  echo "demo smoke did not show shelter completion; see /tmp/nexus-demo-smoke.txt" >&2
  exit 1
fi

echo "recording with VHS…"
vhs assets/demo/demo.tape

# Keep README path in sync (GitHub README embeds docs/assets/demo.gif historically).
mkdir -p docs/assets
cp -f assets/demo/nexus-alpha.gif docs/assets/demo.gif

if command -v identify >/dev/null; then
  identify assets/demo/nexus-alpha.gif || true
fi
ls -lh assets/demo/nexus-alpha.gif assets/demo/nexus-alpha.mp4 docs/assets/demo.gif
echo "done."

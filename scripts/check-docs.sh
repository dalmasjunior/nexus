#!/usr/bin/env bash
# Lightweight documentation integrity checks for Milestone 0.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

required_docs=(
  docs/000_PHILOSOPHY.md
  docs/001_INDEX.md
  docs/002_VISION.md
  docs/003_PRINCIPLES.md
  docs/004_NEXUS_ARCHITECTURE.md
  docs/adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md
  docs/019_ROADMAP.md
  docs/invariants/registry.toml
  docs/certification/waivers.toml
)

missing=0
for path in "${required_docs[@]}"; do
  if [[ ! -f "$path" ]]; then
    echo "missing required document: $path" >&2
    missing=1
  fi
done

if [[ ! -d docs/adrs ]]; then
  echo "missing ADR directory: docs/adrs" >&2
  missing=1
fi

if grep -R --include='*.md' -n $'â€\|â†\|â”' docs >/dev/null 2>&1; then
  echo "mojibake detected in docs; fix UTF-8 encoding" >&2
  missing=1
fi

if [[ "$missing" -ne 0 ]]; then
  exit 1
fi

echo "documentation checks passed"

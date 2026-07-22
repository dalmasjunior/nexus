#!/usr/bin/env bash
# Documentation integrity checks for public alpha (Milestone 3.1).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

missing=0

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

# Validate registry document paths + owners via the Rust TOML loader.
if ! cargo run -q -p nexus-testing --bin nexus-docs-check --locked -- "$ROOT"; then
  missing=1
fi

# Local Markdown link check (relative paths only).
if ! python3 - <<'PY'
import re
import sys
from pathlib import Path

root = Path(".")
link_re = re.compile(r"\[[^\]]*\]\(([^)]+)\)")
failures = []

for path in sorted(root.joinpath("docs").rglob("*.md")):
    text = path.read_text(encoding="utf-8")
    for match in link_re.finditer(text):
        target = match.group(1).strip()
        if target.startswith(("http://", "https://", "mailto:")):
            continue
        if "://" in target:
            continue
        file_part, _, _anchor = target.partition("#")
        if not file_part:
            continue
        resolved = (path.parent / file_part).resolve()
        try:
            resolved.relative_to(root.resolve())
        except ValueError:
            failures.append(f"{path}: link escapes workspace: {target}")
            continue
        if not resolved.is_file():
            failures.append(f"{path}: missing link target '{target}'")

if failures:
    print("markdown link check failed:", file=sys.stderr)
    for item in failures[:50]:
        print(f"  {item}", file=sys.stderr)
    if len(failures) > 50:
        print(f"  ... and {len(failures) - 50} more", file=sys.stderr)
    sys.exit(1)
print("markdown local links ok")
PY
then
  missing=1
fi

if [[ "$missing" -ne 0 ]]; then
  exit 1
fi

echo "documentation checks passed"

#!/usr/bin/env bash
# Local-workspace World certification (Horizon V / M19).
# Stages: compile → static → tests → docs → registry → replay/migration → report.
# Property / performance / chaos stages are declared in docs/certification/waivers.toml.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

REPORT_DIR="${NEXUS_CERT_DIR:-target/certification}"
mkdir -p "$REPORT_DIR"

echo "==> [compile] fmt"
cargo fmt --all -- --check

echo "==> [compile] build"
cargo build --workspace

echo "==> [static] clippy"
cargo clippy --workspace --all-targets -- -D warnings

echo "==> [reducer/unit] test"
cargo test --workspace

echo "==> [docs]"
./scripts/check-docs.sh

echo "==> [registry] invariant completeness"
cargo test -p nexus-testing registry -- --nocapture

echo "==> [waivers] load/validation"
cargo test -p nexus-testing waivers -- --nocapture

echo "==> [replay+migration] corpus + enriched report"
cargo test -p nexus-testing certification -- --nocapture
cargo run -p nexus-testing --bin nexus-cert-report -- "$REPORT_DIR"

if [[ -f docs/certification/waivers.toml ]]; then
  echo "==> [waived stages] (not executed)"
  # shellcheck disable=SC2016
  grep -E '^\s*target\s*=' docs/certification/waivers.toml | sed 's/.*= *"\(.*\)"/  - \1/' || true
fi

echo "local-workspace certification passed"
echo "artifact: ${REPORT_DIR}/report.json"

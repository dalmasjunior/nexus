#!/usr/bin/env bash
# Local-workspace World certification (Horizon V / M19).
# Scope: compile, static checks, tests, docs, invariant registry completeness.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

REPORT_DIR="${NEXUS_CERT_DIR:-target/certification}"
mkdir -p "$REPORT_DIR"

echo "==> fmt"
cargo fmt --all -- --check

echo "==> build"
cargo build --workspace

echo "==> test"
cargo test --workspace

echo "==> clippy"
cargo clippy --workspace --all-targets -- -D warnings

echo "==> docs"
./scripts/check-docs.sh

echo "==> invariant registry"
cargo test -p nexus-testing registry -- --nocapture

echo "==> certification report"
cargo run -p nexus-testing --bin nexus-cert-report -- "$REPORT_DIR"

echo "local-workspace certification passed"
echo "artifact: ${REPORT_DIR}/report.json"

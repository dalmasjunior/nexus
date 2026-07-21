#!/usr/bin/env bash
# Local-workspace World certification (Horizon V / M19–M20 deepen).
# Stages: compile → static → tests → docs → registry → replay/migration → LWT → report.
# Property foundational tests run; performance / full chaos stages remain waived.
# LWT includes controlled reopen + host crash recovery.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

fail_stage() {
  local stage="$1"
  shift
  echo "certification FAILED at stage: ${stage}" >&2
  if [[ $# -gt 0 ]]; then
    echo "$*" >&2
  fi
  exit 1
}

REPORT_DIR="${NEXUS_CERT_DIR:-target/certification}"
LWT_DATA_DIR="${NEXUS_LWT_DATA_DIR:-target/living-world-test-ci}"
LWT_REPORT="${NEXUS_LWT_REPORT:-target/living-world-test/lab-report.json}"
mkdir -p "$REPORT_DIR"

# Refuse cleanup outside workspace/target to avoid deleting host data dirs.
case "$LWT_DATA_DIR" in
  /*)
    LWT_ABS="$LWT_DATA_DIR"
    ;;
  *)
    LWT_ABS="$ROOT/$LWT_DATA_DIR"
    ;;
esac
LWT_ABS="$(cd "$(dirname "$LWT_ABS")" 2>/dev/null && pwd)/$(basename "$LWT_ABS")" || LWT_ABS="$ROOT/$LWT_DATA_DIR"
case "$LWT_ABS" in
  "$ROOT"/target/*|"$ROOT"/target)
    ;;
  *)
    fail_stage "living-world-test-cleanup" \
      "NEXUS_LWT_DATA_DIR must resolve under ${ROOT}/target (got: ${LWT_ABS})"
    ;;
esac

echo "==> [compile] fmt"
cargo fmt --all -- --check || fail_stage "fmt"

echo "==> [compile] build (--locked)"
cargo build --workspace --locked || fail_stage "build"

echo "==> [static] clippy (--locked)"
cargo clippy --workspace --all-targets --locked -- -D warnings || fail_stage "clippy"

echo "==> [reducer/unit] test (--locked)"
cargo test --workspace --locked || fail_stage "test"

echo "==> [property] foundational (proptest, bounded cases)"
cargo test -p nexus-runtime --locked --test property_foundational \
  || fail_stage "property"

echo "==> [docs]"
./scripts/check-docs.sh || fail_stage "docs"

echo "==> [registry] invariant completeness"
cargo test -p nexus-testing --locked registry -- --nocapture || fail_stage "registry"

echo "==> [waivers] load/validation"
cargo test -p nexus-testing --locked waivers -- --nocapture || fail_stage "waivers"

echo "==> [replay+migration] corpus + enriched report"
cargo test -p nexus-testing --locked certification -- --nocapture || fail_stage "replay+migration"
cargo run -p nexus-testing --locked --bin nexus-cert-report -- "$REPORT_DIR" \
  || fail_stage "cert-report"

echo "==> [living-world-test] deepen lab (M20)"
rm -rf "$LWT_ABS"
NEXUS_LWT_DATA_DIR="$LWT_ABS" NEXUS_LWT_REPORT="$LWT_REPORT" \
  cargo run -p nexus-testing --locked --bin nexus-lwt -- run --profile smoke \
  || fail_stage "living-world-test"

if [[ -f docs/certification/waivers.toml ]]; then
  echo "==> [waived stages] (not executed)"
  # shellcheck disable=SC2016
  grep -E '^\s*target\s*=' docs/certification/waivers.toml | sed 's/.*= *"\(.*\)"/  - \1/' || true
fi

echo "local-workspace certification passed"
echo "artifact: ${REPORT_DIR}/report.json"
echo "lab report: ${LWT_REPORT}"

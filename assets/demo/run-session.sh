#!/usr/bin/env bash
# Canonical alpha demo session for VHS / manual recording.
# Drives the public CLI against a local Living World host. Does not print tokens.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
BIN_DIR="${NEXUS_DEMO_BIN_DIR:-$ROOT/target/release}"
HOST_BIN="$BIN_DIR/living-world"
CLI_BIN="$BIN_DIR/nexus"

if [[ ! -x "$HOST_BIN" || ! -x "$CLI_BIN" ]]; then
  echo "missing release bins; run: cargo build --release -p living-world -p nexus-cli --locked" >&2
  exit 1
fi

DEMO_HOME="$(mktemp -d "${TMPDIR:-/tmp}/nexus-demo-home.XXXXXX")"
cleanup() {
  if [[ -n "${HOST_PID:-}" ]] && kill -0 "$HOST_PID" 2>/dev/null; then
    kill "$HOST_PID" 2>/dev/null || true
    wait "$HOST_PID" 2>/dev/null || true
  fi
  rm -rf "$DEMO_HOME"
}
trap cleanup EXIT

export HOME="$DEMO_HOME"
export NEXUS_DATA_DIR="$DEMO_HOME/data"
export NEXUS_CREDENTIAL_FILE="$DEMO_HOME/.nexus/credentials.json"
export NEXUS_BIND="${NEXUS_BIND:-127.0.0.1:7420}"
export NEXUS_TICK_MS="${NEXUS_TICK_MS:-200}"
export NEXUS_AGENTS="${NEXUS_AGENTS:-0}"
export NEXUS_CATCH_UP="${NEXUS_CATCH_UP:-0}"
export RUST_LOG="${RUST_LOG:-warn}"

mkdir -p "$NEXUS_DATA_DIR"
rm -rf "$NEXUS_DATA_DIR"

echo "# Nexus public alpha demo"
echo "# host: $NEXUS_BIND  tick: ${NEXUS_TICK_MS}ms  data: ephemeral"
echo

"$HOST_BIN" >"$DEMO_HOME/host.log" 2>&1 &
HOST_PID=$!

port="${NEXUS_BIND##*:}"
for _ in $(seq 1 50); do
  if bash -c "echo >/dev/tcp/127.0.0.1/${port}" 2>/dev/null; then
    break
  fi
  sleep 0.1
done

echo "## Client connects"
echo
expect <<EOF
set timeout 90
log_user 1
spawn $CLI_BIN $NEXUS_BIND
expect {
  -re {> \$} {}
  timeout { puts stderr "CLI did not reach prompt"; exit 1 }
}
send "look\r"
expect -re {> \$}
send "go forest\r"
expect -re {> \$}
send "look\r"
expect {
  -re {oak-[0-9]+#([0-9]+)} {
    set tree_id \$expect_out(1,string)
  }
  timeout { puts stderr "no harvestable oak-*#id in Lens"; exit 1 }
}
expect -re {> \$}
send "harvest \$tree_id\r"
expect -re {> \$}
send "learn\r"
expect -re {> \$}
send "go village\r"
expect -re {> \$}
send "build\r"
expect -re {> \$}
send "look\r"
expect -re {> \$}
send "quit\r"
expect eof
EOF

echo
echo "## Client disconnected — host keeps World Time"
sleep 2
echo "(host log tail)"
tail -n 8 "$DEMO_HOME/host.log" | sed 's/token=[^ ]*/token=<redacted>/g' || true
echo
echo "## Restart host on the same journal"
kill "$HOST_PID" 2>/dev/null || true
wait "$HOST_PID" 2>/dev/null || true
HOST_PID=""

"$HOST_BIN" >"$DEMO_HOME/host.log" 2>&1 &
HOST_PID=$!
for _ in $(seq 1 50); do
  if bash -c "echo >/dev/tcp/127.0.0.1/${port}" 2>/dev/null; then
    break
  fi
  sleep 0.1
done

echo
echo "## Client resumes (credential stored locally; token not shown)"
expect <<EOF
set timeout 60
log_user 1
spawn $CLI_BIN $NEXUS_BIND
expect {
  -re {> \$} {}
  timeout { puts stderr "resume CLI did not reach prompt"; exit 1 }
}
send "look\r"
expect -re {> \$}
send "quit\r"
expect eof
EOF

echo
echo "# demo complete"

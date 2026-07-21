# Quickstart

Run Nexus Living World locally in minutes.

## Requirements

- Linux, macOS, or Windows with a working Rust toolchain
- Rust **1.85.1** (installed automatically via [`rust-toolchain.toml`](../rust-toolchain.toml))
- `cargo`, `rustfmt`, `clippy`

## Clone and build

```bash
git clone https://github.com/dalmasjunior/nexus.git
cd nexus
cargo build --workspace --locked
```

## Start the host

```bash
cargo run -p living-world
```

Defaults:

| Setting | Default |
|---------|---------|
| Bind | `127.0.0.1:7420` (`NEXUS_BIND`) |
| Data directory | `data/living-world` (`NEXUS_DATA_DIR`) |
| Journal file | `$NEXUS_DATA_DIR/events.sqlite` |
| World Time tick | `1000` ms (`NEXUS_TICK_MS`; `0` disables) |

The host refuses non-loopback binds unless `NEXUS_ALLOW_INSECURE_REMOTE=1`.

## Connect a Client

```bash
cargo run -p nexus-cli
```

On first connect the Client creates a durable Player body (`traveler-<player_id>`) and stores a resume token under `.nexus/credentials.json` (mode `0600` on Unix). Tokens are never printed in full by design.

Useful commands: `help`, `look`, `whoami`, `status`, `go village|forest`, `harvest`, `learn`, `build`, `quit`.

## Solo demo path

```text
look
go forest
harvest
learn
go village
build
look
quit
```

Restart `nexus-cli` (and optionally the host). Persistence should keep Shelter and Entity continuity.

## Two Clients

1. Terminal A: `cargo run -p nexus-cli` → harvest wood, return to village, `offer`
2. Terminal B: second `nexus-cli` → harvest, `accept <offer_id>` or `accept <offer_id> deferred`
3. Optional: `teach`, `observe`, `repay`

Each Player receives a distinct durable body. Legacy seed names `traveler` / `trader` remain NPC seed bodies and are not reclaimed.

## Stop and reopen

- `quit` in the CLI closes the Session; the Entity remains in the World (may show `offline` to others).
- Stop the host with Ctrl+C. Restart `cargo run -p living-world` against the same `NEXUS_DATA_DIR` to continue from committed Events.

## Wipe only Living World data

```bash
# WARNING: destroys local journal/snapshots for this data dir only
rm -rf data/living-world
```

Do **not** delete unrelated paths. Lab data uses `data/living-world-test` or `$NEXUS_LWT_DATA_DIR` under `target/` in CI.

## Troubleshooting

| Symptom | Likely cause | Fix |
|---------|--------------|-----|
| `Connection refused` | Host not running / wrong bind | Start `living-world`; check `NEXUS_BIND` |
| Protocol version error | Client/host mismatch | Rebuild workspace; wire is **v4** |
| `credential_invalid` | Bad token / wrong subject | Remove `.nexus/credentials.json` to mint a new Player (does not delete World Entities) |
| `frame exceeds maximum size` | Oversized JSON line | Stay under `NEXUS_MAX_FRAME_BYTES` (default 65536) |
| Non-loopback bind refused | Safety default | Use `127.0.0.1` or set `NEXUS_ALLOW_INSECURE_REMOTE=1` for local tests only |
| Harvest ambiguous | Multiple Trees | `harvest <tree_id>` from `look` |

## Optional: Docker (loopback only)

```bash
docker compose up --build -d
cargo run -p nexus-cli   # still from the host against 127.0.0.1:7420
docker compose down      # keeps named volume nexus-living-world-data
docker volume rm nexus_nexus-living-world-data   # explicit data wipe only
```

Compose publishes `127.0.0.1:7420` only. Inside the container the process binds `0.0.0.0` with `NEXUS_ALLOW_INSECURE_REMOTE=1` — never publish that to all interfaces on the host.

## Next

- [`ARCHITECTURE_OVERVIEW.md`](ARCHITECTURE_OVERVIEW.md)
- [`PROTOCOL.md`](PROTOCOL.md)
- [`KNOWN_LIMITATIONS.md`](KNOWN_LIMITATIONS.md)
- [`DEVELOPMENT.md`](DEVELOPMENT.md)

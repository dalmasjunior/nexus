# Nexus

> Simulate worlds. Never script stories.

Nexus is a runtime for persistent emergent worlds.

It simulates authoritative Reality. Games, terminals, browsers, and AI agents are **Clients** that connect to a World host. Clients never own World State.

Living World is the first application on Nexus — the host process that keeps Reality alive.

## Status

Horizon II through Milestone 7.

- World host exposes EARST through the observer protocol (`nexus-wire` v2)
- Terminal Client connects remotely with Lens-filtered projections
- Topology: `village ↔ forest`
- Movement Actions are validated by the runtime
- World Time advances on the host without Clients (`NEXUS_TICK_MS`)
- Saplings mature through scheduled reevaluation (not future facts)
- Durable Event journal (SQLite) survives process stop/restart
- Snapshots accelerate reconstruction; corrupt Snapshots fall back safely
- Durable schedules recover after downtime (catch-up); cancellation is explicit
- Observers, subscriptions, projection deltas, and Action resolve after reconnect

## Architecture

```text
nexus-cli (Client)
        │  nexus-wire protocol (TCP JSON lines)
        ▼
living-world (World host)
        │
        ▼
nexus-runtime (authoritative EARST)
        │
        ▼
nexus-persistence (SQLite Event journal)
```

## Workspace

```text
crates/nexus-core       identities, errors, conventions
crates/nexus-events     immutable Events
crates/nexus-domain     Actions, State, Reducers
crates/nexus-runtime    Resolution / World loop
crates/nexus-protocol      Client ↔ host wire messages
crates/nexus-persistence   durable Event journal (SQLite)
crates/nexus-testing       test helpers
crates/nexus-cli           terminal Client (`nexus`)
apps/living-world          World host (`living-world`)
docs/                      constitutional documentation
```

## Requirements

- Rust 1.85+
- `cargo`, `rustfmt`, `clippy`

## Run a playable World

Terminal 1 — start the World host:

```bash
cargo run -p living-world
```

Terminal 2 — connect a Client:

```bash
cargo run -p nexus-cli
# or: cargo run -p nexus-cli -- 127.0.0.1:7420
```

### Client commands

```text
look
go forest
go village
help
quit
```

The Client can disconnect. The host keeps the World.

Bind address defaults to `127.0.0.1:7420`. Override with `NEXUS_BIND`.

World Time ticks every `NEXUS_TICK_MS` milliseconds on the host (default `1000`; `0` disables).

Durable history is stored under `NEXUS_DATA_DIR` (default `data/living-world/events.sqlite`). Stop and restart the host; the same World continues from committed Events, optionally accelerated by Snapshots. Overdue schedules are recovered via wall-clock catch-up (`NEXUS_CATCH_UP`, `NEXUS_TICK_MS`).

## Quality gates

```bash
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
./scripts/check-docs.sh
```

## Architecture notes

Authoritative execution follows EARST:

```text
Entity → Action → Resolution → State → Time
```

Canonical semantics: [`docs/adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md`](docs/adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md)

Start reading at [`docs/001_INDEX.md`](docs/001_INDEX.md).

## Dependency Policy

- Prefer the Rust standard library.
- New third-party crates require justification and an ADR when structural.
- No graphical, rendering, or game-engine dependencies in runtime crates.
- Clients must not gain direct access to Runtime State.

## Versioning

Crates share the workspace version (`0.1.0` during early milestones).

# Nexus

> Nexus is an experimental open-source runtime for persistent worlds that continue, evolve, and remember when no player is connected.

![Demo placeholder](docs/assets/demo.gif)

> Replace this GIF with the recorded public-alpha demo once `docs/assets/demo.gif` is published (Milestone 6.3). Until then, follow the [suggested demo path](#suggested-demo-path) below.

## Status

**`v0.1.0-alpha.1` developer preview — local-only.**

This is not a hosted multiplayer service, not a graphical engine, and not production “World Certified” status. Quality evidence is **local-workspace** certification: build, tests, clippy, docs, registry, replay corpus, foundational property tests, and Living World Test (`smoke` profile) via [`./scripts/certify.sh`](scripts/certify.sh).

CI: [![CI](https://github.com/dalmasjunior/nexus/actions/workflows/ci.yml/badge.svg)](https://github.com/dalmasjunior/nexus/actions/workflows/ci.yml)

## Why Nexus?

- **Authoritative Reality** — the World host decides; Clients never mutate State directly.
- **Intentions, not scripts** — Clients submit Actions; Resolution may accept, reject, or duplicate.
- **Event-derived State** — history is append-only; State is rebuilt from Events (and optional Snapshots).
- **Causal World Time** — schedules mature through Time, not Client heartbeats.
- **The World continues** — deterministic host Controllers and Time advance without connected Players.

## Quickstart

Requires Rust **1.85.1** ([`rust-toolchain.toml`](rust-toolchain.toml)).

```bash
git clone https://github.com/dalmasjunior/nexus.git
cd nexus
cargo build --workspace --locked

# Terminal 1 — Living World host (loopback only by default)
cargo run -p living-world

# Terminal 2 — terminal Client
cargo run -p nexus-cli
```

Fresh World (deletes **only** the Living World journal directory):

```bash
rm -rf data/living-world
cargo run -p living-world
```

Default bind: `127.0.0.1:7420` (`NEXUS_BIND`). Default data: `data/living-world` (`NEXUS_DATA_DIR`).

**Security:** do not expose the TCP port to the public internet. Non-loopback bind requires `NEXUS_ALLOW_INSECURE_REMOTE=1` and is for local tests only (no TLS).

More detail: [`docs/QUICKSTART.md`](docs/QUICKSTART.md).

## Suggested demo path

In `nexus-cli` after connect:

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

Restart the CLI (and optionally the host). `look` again — Shelter and Entity continuity should remain. Two Clients can cooperate on harvest/trade; see [`docs/QUICKSTART.md`](docs/QUICKSTART.md).

## Architecture (short)

```text
nexus-cli / external Clients
        │  nexus-wire v4 (TCP JSON Lines)
        ▼
living-world (host: sessions, ticker, bootstrap, Controllers)
        │
        ▼
nexus-runtime (EARST Resolution)
        │
        ▼
nexus-persistence (SQLite Event journal)
```

Kernel crates stay free of Living World FSMs; Living World owns bootstrap and deterministic agents. Domain Actions/Events that still encode village/forest content are documented debt ([`docs/adrs/ADR-0004_KERNEL_LIVING_WORLD_BOUNDARY.md`](docs/adrs/ADR-0004_KERNEL_LIVING_WORLD_BOUNDARY.md)).

Overview: [`docs/ARCHITECTURE_OVERVIEW.md`](docs/ARCHITECTURE_OVERVIEW.md).

## Capabilities in this alpha

- Durable Event journal, Snapshots, schedule recovery / catch-up
- Player / Observer / Controller sessions with resume tokens (wire **v4**)
- Village ↔ forest movement, harvest, crafting, Teach/Observe, guild stance, barter/debt
- Forest wolf Controller (same-Boundary combat, loot, respawn shortcut)
- Deterministic gatherer/builder Agents on the host (`NEXUS_AGENTS`, default on)
- External AI Observer/Controller **stubs** only (flags default off; no LLM in the host)

## Known limitations

See [`docs/KNOWN_LIMITATIONS.md`](docs/KNOWN_LIMITATIONS.md). Highlights: local-only transport, alpha protocol, minimal topology (not ADR-0002 millford-scale geography), no graphical Client, no scale/HA claims, limited migrations.

## Quality evidence

```bash
./scripts/certify.sh
# → target/certification/report.json (local-workspace)
# → LWT smoke profile under target/living-world-test-ci
```

Also: `cargo test --workspace --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `./scripts/check-docs.sh`.

Invariants: [`docs/invariants/registry.toml`](docs/invariants/registry.toml). Waivers: [`docs/certification/waivers.toml`](docs/certification/waivers.toml).

## Contributing

Start with [`CONTRIBUTING.md`](CONTRIBUTING.md) (when present) and [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md). Agent-oriented workspace notes: [`AGENTS.md`](AGENTS.md).

## Documentation map

| Path | Audience |
|------|----------|
| [`docs/QUICKSTART.md`](docs/QUICKSTART.md) | Run locally in minutes |
| [`docs/ARCHITECTURE_OVERVIEW.md`](docs/ARCHITECTURE_OVERVIEW.md) | Package/EARST map |
| [`docs/PROTOCOL.md`](docs/PROTOCOL.md) | Wire v4 |
| [`docs/KNOWN_LIMITATIONS.md`](docs/KNOWN_LIMITATIONS.md) | Honest alpha bounds |
| [`docs/001_INDEX.md`](docs/001_INDEX.md) | Full constitutional index |
| [`docs/adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md`](docs/adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md) | EARST canon |
| [`docs/019_ROADMAP.md`](docs/019_ROADMAP.md) | Product roadmap |

## Security warning

- Default bind is loopback. Remote bind without TLS is **not** production security.
- Session resume tokens are stored hashed server-side and in a local Client credential file — treat them like passwords for a toy LAN, not as account security.
- Report vulnerabilities per [`SECURITY.md`](SECURITY.md) when present.

## License

Licensed under either of

- Apache License, Version 2.0 ([`LICENSE-APACHE`](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([`LICENSE-MIT`](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in Nexus by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

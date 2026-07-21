# Nexus

> Simulate worlds. Never script stories.

Nexus is a runtime for persistent emergent worlds.

It simulates authoritative Reality. Games, terminals, browsers, and AI agents are **Clients** that connect to a World host. Clients never own World State.

Living World is the first application on Nexus — the host process that keeps Reality alive.

## Status

Horizon V (M18 registry, M19 local-workspace certification, M20 deepen Living World Test) on top of Horizon IV autonomy, Horizon III, and Creatures C0/C1. M21 partitioning remains blocked pending a measured bottleneck.

- Player control of Entities (`nexus-wire` v3)
- Crafting: Tree → WoodBatch → timed Process → Shelter
- Practice quality, Teach / Observe (Knowledge ≠ mastery)
- Builders Guild reputation projections (Event-derived)
- Village Market barter + deferred Debt / default
- Deterministic host Agents (`gatherer` / `builder`; `NEXUS_AGENTS`, default on)
- Institutional deferred-credit gate + private `guild_record` notes
- External AI Clients only (stubs; flags default off — no LLM in the host)
- Forest wolf: host Controller, same-Boundary combat, loot, respawn
- Durable journal, World Time ticker, catch-up after downtime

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
apps/nexus-ai-observer     external AI observer stub (query-only)
apps/nexus-ai-controller   external AI controller stub (allowlisted Actions)
docs/                      constitutional documentation
```

## Requirements

- Rust **1.85.1** via [`rust-toolchain.toml`](rust-toolchain.toml) (rustup installs it automatically)
- MSRV declared as `rust-version = "1.85"`
- `cargo`, `rustfmt`, `clippy`

## Run a playable World

Terminal 1 — start the World host:

```bash
cargo run -p living-world
```

Fresh World (wipe journal):

```bash
rm -rf data/living-world
cargo run -p living-world
```

Terminal 2 — connect as the primary traveler:

```bash
cargo run -p nexus-cli
```

Optional Terminal 3 — second Client receives control of `trader` (teach / market):

```bash
cargo run -p nexus-cli
```

Bind address defaults to `127.0.0.1:7420`. Override with `NEXUS_BIND`.

### Suggested solo path (Horizon III gate)

```text
look
go forest
harvest              # waits for World Time; prints harvest complete + Lens
learn
go village
build                # waits for World Time; prints shelter build complete + Lens
quit
# restart nexus-cli — Entity and Shelter should still be there
look
```

With ticker at 1s (`NEXUS_TICK_MS=1000`):
- harvest / shelter: ~3 ticks each
- forest regrowth after harvest: ~10 ticks until a Sapling appears, then ~3 ticks to mature (`regrowth:` in Lens)
- boot seeds **2** forest Trees so co-op Clients can harvest in parallel (`harvest <id>` when more than one)

`quit` closes the Client Session. The traveler Entity remains in the World (by design) but other Clients see it marked `offline` until that Player reconnects.

### Suggested two-Client path

1. Client A (`traveler`): `go forest` → `harvest` (or `harvest <id>`) → `go village` → `offer`
2. Client B (`trader`): `go forest` → `harvest` / `harvest <id>` → `go village` → `accept <offer_id>` or `accept <offer_id> deferred`
3. Optional: A `teach <trader_id>`; B `observe` while A builds; after deferred due time, B `repay <debt_id>` or let Debt default
4. Both quit; restart host + CLIs; confirm Offer/Debt/Shelter/guild stance survived absence

### Client commands

```text
look
sync
go <village|forest>
harvest [id]
cancel-harvest
learn
build
cancel-build
teach <entity_id>
observe
offer
accept <offer_id> [deferred]
cancel-offer <offer_id>
repay <debt_id>
strike <entity_id>
fight <entity_id>
resolve <action_id>
help
quit
```

### Creatures (C0/C1)

Boot seeds one `forest_wolf` in the forest. Detection/attack range is the same Boundary.
The host Controller attacks online Travelers in the forest (watch host logs / your `health=`).
Use `fight <id>` for paced auto-strikes (~1 World tick apart) until the wolf dies, or `strike` once at a time.
Wolf: 3 HP, bite damage 1, cooldown 2 ticks, respawn 5 ticks, loot `pelt` (WoodBatch).

The Client can disconnect. The host keeps the World.

World Time ticks every `NEXUS_TICK_MS` milliseconds on the host (default `1000`; `0` disables).

Durable history is stored under `NEXUS_DATA_DIR` (default `data/living-world/events.sqlite`). Stop and restart the host; the same World continues from committed Events. Overdue schedules recover via wall-clock catch-up (`NEXUS_CATCH_UP`, `NEXUS_TICK_MS`).

On boot the host ensures: at least two harvestable Trees, a forest wolf, Builders Guild policy, and village Entities `trader`, `gatherer`, and `builder`.

### Horizon IV — autonomy without AI in the host

Living World runs **deterministic** Agent Controllers (not an LLM). They propose ordinary Actions with `initiated_by: None`. Human Sessions that control `gatherer`/`builder` pause that agent (takeover).

| Env | Default | Role |
|-----|---------|------|
| `NEXUS_AGENTS` | `1` | Host gatherer/builder Controllers |
| `NEXUS_EXTERNAL_AI_OBSERVER` | `0` | Accept `ai-observer:*` Sessions (queries only; Actions rejected) |
| `NEXUS_EXTERNAL_AI_CONTROLLER` | `0` | Accept `ai-controller:*` Sessions (allowlisted Actions) |

```bash
# optional external stubs (host flags must be 1)
NEXUS_EXTERNAL_AI_OBSERVER=1 cargo run -p living-world
cargo run -p nexus-ai-observer

NEXUS_EXTERNAL_AI_CONTROLLER=1 cargo run -p living-world
cargo run -p nexus-ai-controller
```

AI never runs inside the Living World process — only as external Clients.

## Quality gates

Preferred (Horizon V local-workspace certification + Living World Test):

```bash
./scripts/certify.sh
# writes target/certification/report.json
# includes replay hashes, identity migration, waivers, artifact_hash
# runs nexus-lwt deepen lab under target/living-world-test-ci
```

Living World Test lab (manual):

```bash
cargo run -p nexus-testing --bin nexus-lwt -- run --count 80
# lab-report.json: growth metrics + controlled reopen + crash recovery
```

Equivalent individual gates (use `--locked` so local and CI share the same `Cargo.lock`):

```bash
cargo build --workspace --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --all -- --check
./scripts/check-docs.sh
```

- Reality Invariants: [`docs/invariants/registry.toml`](docs/invariants/registry.toml)
- Certification waivers: [`docs/certification/waivers.toml`](docs/certification/waivers.toml)

`local-workspace` certification is not full production “World Certified” status.

## Documentation

Start at [`docs/001_INDEX.md`](docs/001_INDEX.md). Canonical EARST is [`docs/adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md`](docs/adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md). Roadmap: [`docs/019_ROADMAP.md`](docs/019_ROADMAP.md). Agent onboarding: [`AGENTS.md`](AGENTS.md).

## License

Licensed under either of

- Apache License, Version 2.0 ([`LICENSE-APACHE`](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([`LICENSE-MIT`](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in Nexus by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.

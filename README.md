# Nexus

> Simulate worlds. Never script stories.

Nexus is a runtime for persistent emergent worlds.

It simulates authoritative Reality. Games, terminals, browsers, and AI agents are clients and observers built on top of it.

Living World is the first application on Nexus — not the runtime itself.

## Status

Milestone 0 — Repository and Engineering Foundation.

## Workspace

```text
nexus/
├── crates/
│   ├── nexus-core/       # identities, errors, conventions
│   ├── nexus-events/     # event scaffolding
│   ├── nexus-domain/     # domain concepts
│   ├── nexus-runtime/    # authoritative runtime orchestration
│   ├── nexus-testing/    # shared test helpers
│   └── nexus-cli/        # headless CLI (`nexus`)
├── apps/
│   └── living-world/     # Living World application stub
├── docs/                 # constitutional and runtime documentation
├── scripts/              # repository checks
└── tests/                # workspace integration tests
```

## Requirements

- Rust 1.85+ (CI uses stable)
- `cargo`, `rustfmt`, `clippy`

## Commands

```bash
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
./scripts/check-docs.sh
cargo run -p nexus-cli
cargo run -p living-world
```

## Architecture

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
- Applications under `apps/` may grow independently; they must not invert runtime authority.

## Versioning

Crates share the workspace version (`0.1.0` during Milestone 0).

Semantic versioning applies once the runtime publishes a stable API surface.

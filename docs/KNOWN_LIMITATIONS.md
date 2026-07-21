# Known limitations

Honest bounds for `v0.1.0-alpha.1`.

## Transport and security

- Local-only by default (`127.0.0.1`).
- No TLS, no production authentication, no multi-tenant isolation.
- Resume tokens are a LAN demo credential, not account security.
- Frame/session limits exist; they are not a threat model completion.

## Protocol

- `nexus-wire` **v4** is an alpha protocol. Compatibility is best-effort within the tag, not a 1.0 guarantee.
- See [`COMPATIBILITY.md`](../COMPATIBILITY.md).

## World content

- Topology is the minimal village ↔ forest demonstrator.
- ADR-0002 geography (`millford`, `haven`, …) is **not** implemented.
- Domain Actions/Events still carry Living World content knowledge inside shared crates (documented extraction debt).

## Runtime behavior

- Deterministic Agent Controllers are ephemeral process memory (roster rebuilt on boot).
- Creature respawn is a gameplay shortcut, not ecology simulation.
- Catch-up after downtime is wall-clock based and capped; it is not a distributed clock.

## Scale and operations

- No sharding, partitioning, or multi-writer failover (M21 blocked).
- No availability or latency SLO.
- Performance stage remains waived; LWT metrics are observational ceilings, not benchmarks.
- Full chaos suite remains waived beyond a single host `SIGKILL` crash recovery path in LWT.

## Clients

- No graphical Client in-tree.
- AI Observer/Controller are stubs behind host flags; no LLM runs in the Living World process.

## Data

- SQLite local journal only in this slice.
- Migrations are limited; baseline Worlds may be incompatible across major schema bumps — see release notes.

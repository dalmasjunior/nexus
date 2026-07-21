# Architecture overview

Short map of the Nexus workspace for newcomers. Deep design lives under the constitutional docs linked at the end.

## Packages

```text
crates/nexus-core          identities, NexusError, conventions
crates/nexus-events        immutable Event records / schema version
crates/nexus-domain        Actions, WorldState, Reducers, Lens
crates/nexus-runtime       Resolution / submit / tick / rebuild
crates/nexus-protocol      nexus-wire v4 messages + codec
crates/nexus-persistence   SQLite EventJournal, Snapshots, schedules
crates/nexus-testing       certification, LWT, evidence catalog
crates/nexus-cli           terminal Client (no Runtime dependency)
apps/living-world          World host: bootstrap, sessions, Controllers
apps/nexus-ai-*            external AI Client stubs (flags default off)
```

## EARST flow

```text
Client Action
    → host adapts ClientAction → domain Action (+ idempotency key)
    → Runtime Resolution
    → append Event(s) in one journal transaction
    → Reducer materializes State
    → Lens projects for Observer
    → wire snapshot/delta / ActionResult
```

Rejected Actions are **Action Results**, not automatic Events.

## Reality vs State vs history vs projection

| Concept | Meaning |
|---------|---------|
| Reality | Authoritative World process + journal |
| History | Append-only Events |
| State | Derived materialization at a revision |
| Projection | Observer Lens view (not raw State dump) |

## Kernel × Living World boundary

Stage A (public alpha): Living World owns bootstrap, seed policies, and deterministic Agent Controllers. `nexus-runtime` must not contain gatherer/builder FSMs.

Stage B (post-alpha debt): extract remaining village/forest-specific Action/Event coupling into a Living World domain module. See [`adrs/ADR-0004_KERNEL_LIVING_WORLD_BOUNDARY.md`](adrs/ADR-0004_KERNEL_LIVING_WORLD_BOUNDARY.md).

Topology expansion (`millford` / ADR-0002) is **not** implemented in this alpha.

## Deeper reading

- [`adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md`](adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md)
- [`004_NEXUS_ARCHITECTURE.md`](004_NEXUS_ARCHITECTURE.md)
- [`013_NETWORK_PROTOCOL.md`](013_NETWORK_PROTOCOL.md)
- [`014_PERSISTENCE.md`](014_PERSISTENCE.md)
- [`PROTOCOL.md`](PROTOCOL.md)

# Public Alpha Baseline — `d984d9d`

> Verifiable starting point for the Nexus public alpha preparation.
> This document records what exists at the freeze commit. It does not claim certification success or future topology delivery.

---

- Project: Nexus
- Document: BASELINE_D984D9D
- Status: Recorded
- Baseline commit: `d984d9d69a82277c92e79384fd4752228d73a845`
- Baseline date: 2026-07-16
- Branch at freeze: `main`
- Target release: `v0.1.0-alpha.1`

---

## Packages

Workspace packages at baseline: **11**

| Package | Role |
|---------|------|
| `nexus-core` | IDs, WorldTime, shared errors |
| `nexus-events` | Event envelope / history metadata |
| `nexus-domain` | Living World Actions, Events, reducers |
| `nexus-runtime` | EARST pipeline, schedules, agents (coupled) |
| `nexus-protocol` | `nexus-wire` messages |
| `nexus-persistence` | SQLite journal, snapshots, schedules |
| `nexus-testing` | Invariant registry, certification, LWT |
| `nexus-cli` | Terminal Client |
| `living-world` | Authoritative World host |
| `nexus-ai-observer` | External AI Observer stub |
| `nexus-ai-controller` | External AI Controller stub |

---

## Confirmed capabilities

These exist in code at the baseline commit:

- Authoritative EARST runtime (Entity → Action → Resolution → State → Time)
- Append-only SQLite Event journal with replay and snapshots
- Persistent schedules with recovery after reopen
- World Time independent of connected Clients
- Protocol `nexus-wire` **v3** (TCP, JSON Lines)
- Player / Observer / Lens / control grants / reconnect by numeric IDs
- Playable `nexus-cli` Client
- Topology **`village` ↔ `forest`** only
- Timed harvest, crafting (Tree → WoodBatch → Shelter), knowledge and quality
- Builders Guild reputation, barter market, debt and default
- Forest wolf with combat, loot, and respawn
- Deterministic gatherer/builder Agent Controllers in-host
- External AI Observer/Controller stubs behind host flags (default off)
- Reality Invariant Registry and Living World Test lab harness

---

## Known limitations (baseline)

Do not treat these as implemented product claims:

- CI historically ran as a single opaque job; public history may be red.
- Workspace `repository` metadata pointed at `https://github.com/local/nexus`.
- Dual license files (`LICENSE-MIT` / `LICENSE-APACHE`) were absent despite Cargo metadata.
- Client Action outcome mapping could fail after commit (idempotency gap).
- Session resume accepted guessable numeric Player/Observer IDs without tokens.
- Host effectively offered two reclaimable bodies (`traveler` / `trader`).
- AI Observer path could open through player session helpers.
- Frame reads via `BufRead::lines()` had no hard size bound.
- `nexus-runtime` contained Living World–specific agent names and bootstrap knowledge.
- Certification property/perf/chaos stages were waived; “chaos kill” was controlled close/reopen.
- No public contribution, security, or support policy files.
- No reproducible public demo GIF or multiplatform release pipeline.
- **ADR-0002 Living World Topology v1 is `Proposed`, not implemented.** Topology remains `village` ↔ `forest`.

---

## CI status at baseline

At freeze, `.github/workflows/ci.yml` defined one job (`quality`) that ran `./scripts/certify.sh` on `ubuntu-latest` with the floating `stable` toolchain.

This baseline document does **not** assert that certification passed on that commit. Public Actions history must be treated as potentially red until Phase 0 restores green, locked, split gates.

Protocol at baseline: **`nexus-wire` v3**.

---

## Topology at baseline

```text
village ↔ forest
```

ADR-0002 (`millford`, `haven`, `oakwood`, `deep_forest`, `river`, `quarry`, `hills`, `road`) remains **Proposed** and is out of scope for claiming alpha capabilities. Implementing that graph is a post-alpha track.

---

## Stabilization note

Public alpha work stabilizes **this** commit’s Reality surface: correctness, identity, local security bounds, architectural honesty, onboarding, community files, evidence, and release packaging.

It does **not** expand gameplay systems or promote Proposed ADRs to “shipped” without code and tests.

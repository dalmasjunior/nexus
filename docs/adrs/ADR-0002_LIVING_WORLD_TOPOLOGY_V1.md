# ADR-0002 — Living World Topology v1 (Multiplayer Beta)

> **"The map is a graph of places that keep living when nobody is watching."**

---

- Project: Nexus
- Document: ADR-0002_LIVING_WORLD_TOPOLOGY_V1
- Status: Proposed
- Version: 1.0
- Decision Date: 2026-07-16

---

# Context

The Living World host today bootstraps a minimal topology:

```text
village ↔ forest
```

That slice proved EARST, persistence, economy, agents, and local certification. It is too small for a multiplayer beta:

- one settlement cannot host distinct Player presence, regional trade, or divergent local history;
- biomes are implicit (forest = Trees) rather than declared Boundary kinds;
- autonomous life is concentrated on two named Agents;
- observers have almost no geography to navigate or share.

Horizon V still forbids partitioning (M21) until a measured bottleneck exists. The beta MUST therefore remain a **single authoritative runtime** with a richer Boundary graph, not a distributed map.

Players remain external (`007_PLAYER_MODEL`): Session / Observer / control grant. Entities and settlements persist when Sessions close.

---

# Decision

Adopt **Living World Topology v1** as the target World layout for the first multiplayer beta.

## Spatial model

1. Reality geography is a **named Boundary graph** (nodes + undirected connections).
2. There are **no coordinates, tiles, or procedural heightmaps** in v1.
3. Each Boundary has a **kind** (biome / settlement class) that Resolution and seed policies may consult.
4. Movement remains `MoveEntity` validated by `are_connected` and control grants.
5. Combat range, market venue, and institution scope remain Boundary-local unless a later ADR widens them.

## Topology graph (v1)

```text
                    hills
                      |
        river —— millford —— oakwood —— deep_forest
                    |    \
                 quarry   road
                            |
                          haven
```

| Boundary | Kind | Role in beta |
|----------|------|----------------|
| `millford` | `settlement` | Primary town: Market, Builders Guild, default spawn / bind venue |
| `haven` | `settlement` | Secondary village: secondary spawn, lighter economy |
| `oakwood` | `forest` | Harvestable Trees, forest Creature, gatherer work |
| `deep_forest` | `forest_deep` | Higher risk / scarcer access; regrowth still applies |
| `river` | `river` | Future extraction / trade flavor; travel corridor |
| `quarry` | `mine` | Future stone / advanced build inputs |
| `hills` | `hills` | Transit / scarcity buffer |
| `road` | `road` | Corridor between `millford` and `haven` |

### Required connections

```text
millford ↔ oakwood
oakwood  ↔ deep_forest
millford ↔ river
millford ↔ quarry
millford ↔ hills
millford ↔ road
road     ↔ haven
```

No other edges in v1. Expanding the graph requires an ADR amendment or a superseding topology ADR.

## Biome / kind semantics (v1)

Kinds are **declarative labels** on Boundaries, not a separate simulation layer.

| Kind | Seed / rule expectations |
|------|---------------------------|
| `settlement` | Travelers, Market offers, institutions; no wild Tree harvest |
| `forest` | Standing Trees / Saplings; forest Creature allowed; regrowth |
| `forest_deep` | Same resource class as forest; may tighten encounter / travel policy later |
| `river` | No Trees; reserved for future resource Actions |
| `mine` | No Trees; reserved for future extract Actions |
| `hills` | Transit; sparse seed |
| `road` | Transit between settlements; sparse seed |

Resource Actions MUST reject wrong-kind Boundaries (e.g. `HarvestTree` only in `forest` / `forest_deep`).

## Population seed (v1)

Bootstrap (or durable ensure) MUST create a living population that continues **without connected Players**.

| Location | Entities / policies | Autonomy |
|----------|---------------------|----------|
| `millford` | `gatherer`, `builder`, `trader`; Builders Guild policy | Deterministic AgentController for gatherer/builder; trader may remain passive until a role FSM exists |
| `haven` | `gatherer-haven`, `builder-haven` (or equivalent named pair) | Same FSM policies, distinct Entity identities |
| `oakwood` / `deep_forest` | Harvestable Trees (target count), forest Creature | Schedules + creature Controller |
| others | Empty or minimal props | No requirement for Agents in v1 |

Rules:

- Autonomous Controllers remain **in-host** and deterministic by default.
- External AI Controllers (local Llama, etc.) are optional Clients; they MUST NOT be required for World continuity.
- Player-controlled Travelers are created/bound through existing Player model; they do not replace seed Agents.
- Disconnect does not delete Entities or revoke the need for World autonomy.

## Multiplayer beta contract

Topology v1 is sized for a **small concurrent Player beta** on one host:

1. **Authority** — one Living World process; Clients observe via Lens and submit Actions over `nexus-wire`.
2. **Capacity expectation (soft)** — design for roughly **8–16** concurrent Sessions before intentional load work; not a scalability claim.
3. **Presence** — Lens SHOULD surface online/offline Travelers; offline bodies remain in State.
4. **Spawn / bind** — default Player embodiment enters at `millford` unless a later policy chooses `haven`.
5. **Contention** — Trees, Offers, control grants, and revision conflicts are part of the beta; they are features of shared Reality, not bugs to erase with instancing.
6. **No sharding** — M21 partitioning remains out of scope until profiling proves a bottleneck and fencing exists.
7. **Lab** — Living World Test SHOULD eventually seed this graph (or a strict subset that still includes two settlements) so longevity tests match beta geography.

## Compatibility with current Worlds

Existing journals that contain only `village` / `forest` are **legacy topology**.

Migration policy for beta:

- **Preferred for public beta:** start a fresh World under Topology v1 (`NEXUS_DATA_DIR` clean or new).
- **Optional compatibility:** a one-shot migration may rename `village`→`millford` and `forest`→`oakwood` and insert the remaining Boundaries + edges. If implemented, it MUST be explicit, versioned, and replay-safe — not silent reshape on every boot.

Until migration code exists, Topology v1 applies to **new** Worlds only.

---

# Consequences

## Positive

- Players share a readable geography with more than one settlement.
- Agents and biomes give the World motion without requiring a Player login.
- Beta scope stays inside single-runtime EARST (no premature M21).
- Clear extension points (`river`, `quarry`) without implementing every extraction chain on day one.

## Negative / cost

- `WorldCreated` / bootstrap / Lens projections must grow beyond two Boundaries.
- Tests and LWT seeds must be updated; golden hashes will change.
- More Surfaces for Move / harvest / market bugs under concurrency.
- Name churn (`village` → `millford`) if compatibility is attempted.

## Invariants preserved

- Client never mutates State directly.
- Rejection remains Action Result unless elevated to Event by existing rules.
- AI never runs inside the World host process.
- Continuity without Players remains mandatory.

---

# Alternatives considered

1. **Keep `village` ↔ `forest` for beta** — Rejected: too small for multiplayer presence and regional story.
2. **Procedural coordinate map / tiles** — Rejected for v1: conflicts with current Boundary graph model and adds engine scope Nexus explicitly deferred.
3. **Many settlements + 1k Agents immediately** — Rejected: roadmap SHOULD, not beta MUST; continuity and correctness first.
4. **Externalize all AgentControllers for scale** — Rejected as a topology prerequisite; in-host deterministic Agents remain the default life support.
5. **Partition by region for beta** — Rejected: M21 preconditions unmet.

---

# Risks

| Risk | Severity | Mitigation |
|------|----------|------------|
| Bootstrap complexity breaks reopen / schedule IDs | HIGH | Extend journal allocator coverage; LWT chaos + replay gates |
| Multiplayer contention feels unfair (tree starvation) | MEDIUM | Extra Trees in forest kinds; clear Lens feedback on Rejected |
| Players ignore `haven` / empty regions | MEDIUM | Seed haven Agents; soft spawn hints in Client docs |
| Scope creep into full biome simulation | MEDIUM | Kinds stay labels until a dedicated resource ADR |
| Legacy Worlds diverge from docs | LOW | Fresh beta Worlds; document migration as optional |

---

# Rollback plan

1. Mark this ADR **Superseded** or revert Status to Rejected with rationale.
2. Keep code paths that still understand two-Boundary Worlds for journal replay.
3. Beta Worlds on Topology v1 may be archived; new Worlds can pin legacy `village`↔`forest` only if a superseding ADR allows it.
4. No production partition/fencing work is implied by accepting this ADR — rollback does not touch M21.

---

# Implementation notes (non-normative)

Suggested delivery slices after acceptance:

1. Domain: Boundary kind on create + richer `WorldCreated` (or follow-up Events) materializing the graph.
2. Runtime bootstrap / `ensure_*` keyed by Boundary name and kind.
3. AgentController: drive millford + haven pairs.
4. Protocol/Lens: list Boundaries, kinds, connections for Clients.
5. Docs: `019` Initial Topology pointer; AGENTS beta spawn notes.
6. LWT: seed Topology v1 subset and assert two settlements + chaos reopen.

These notes do not authorize implementation by themselves; acceptance of this ADR authorizes the target shape.

---

# References

- `docs/000_PHILOSOPHY.md` — World First; inhabitants over waiting NPCs
- `docs/007_PLAYER_MODEL.md` — Player ≠ Entity; Session continuity
- `docs/019_ROADMAP.md` — Initial Topology; Initial World Fantasy; M20/M21 gates
- `docs/adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md` — EARST authority
- `docs/018_TESTING.md` — Living World Test geography should track beta

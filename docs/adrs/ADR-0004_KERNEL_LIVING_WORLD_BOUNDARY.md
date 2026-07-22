# ADR-0004 — Kernel × Living World Boundary

> **"The runtime demonstrates a World; it must not become that World forever."**

---

- Project: Nexus
- Document: ADR-0004_KERNEL_LIVING_WORLD_BOUNDARY
- Status: Accepted
- Version: 1.0
- Decision Date: 2026-07-21

---

# Context

At public-alpha baseline, `nexus-runtime` contains Living World–specific knowledge: deterministic `gatherer`/`builder` Agent Controllers, forest tree targets, wolf seed helpers, and bootstrap policies. The Living World host (`apps/living-world`) is the product demonstrator, but the package graph does not yet make that boundary obvious to a stranger reading the repository.

The public alpha must be **honest**: the runtime is an experimental EARST engine demonstrated by Living World, not a finished generic production engine. Full extraction into a plugin/`WorldModule` architecture is valuable but larger than the alpha gate.

---

# Decision

## Stage A — required before `v0.1.0-alpha.1`

1. Deterministic Agent Controllers leave `nexus-runtime` and live under Living World (app or domain crate).
2. Living World–specific bootstrap/seed (`ensure_*` for trees, wolf, guild, trader/gatherer/builder, body policy) is owned by the Living World host.
3. The Living World host is modularized into cohesive modules (config, session, transport, dispatch, projection, controllers).
4. README and architecture docs call the runtime an **experimental runtime demonstrated by Living World**.
5. Concrete Actions/Events/State types may remain in shared crates for alpha, but this coupling is **declared debt**, not a feature claim.

## Stage B — post-alpha, before multiple domains

Target layout (guidance, not frozen API):

```text
nexus-core           IDs, WorldTime, errors, version
nexus-events         generic envelope + history metadata
nexus-persistence    generic journal/snapshot
nexus-runtime        EARST pipeline parameterized by WorldModule
living-world-domain  Actions, Events, reducers, schedules, rules
living-world-host    protocol, sessions, ticker, bootstrap, controllers
```

Future contract sketch:

```rust
pub trait WorldModule {
    type State;
    type Action;
    type Event;
    type Schedule;

    fn resolve(&self, state: &Self::State, action: &Self::Action)
        -> Resolution<Self::Event>;
    fn reduce(&self, state: &mut Self::State, event: &Self::Event)
        -> NexusResult<()>;
    fn reevaluate(&self, state: &Self::State, schedule: &Self::Schedule)
        -> Resolution<Self::Event>;
}
```

Stage B must address serialization, replay corpora, schedule storage, migrations, and the cost of generics vs object safety. **Stage B is not claimed by the public alpha.**

## Agent roster

Controllers resolve Entity identities from an explicit roster supplied at bootstrap (`AgentRoster { gatherers, builders }`), not by scanning global names each tick.

---

# Consequences

## Positive

- Public architecture matches the product story.
- Runtime crate no longer encodes village fantasy by name.
- Debt is visible for Stage B extraction.

## Negative / cost

- Temporary duplication of helpers while moving code.
- Shared Action/Event enums still couple domain to runtime in alpha.

## Explicit debt

| Debt | Tracking |
|------|----------|
| Domain Actions/Events/State still shared | Stage B `living-world-domain` |
| Runtime still knows forest/village topology helpers until bootstrap move completes | Milestone 2.3 |
| No dynamic plugin loading | Out of alpha scope |

---

# Alternatives considered

1. **Full WorldModule before alpha** — Rejected: delays honesty and correctness work.
2. **Leave agents in runtime** — Rejected: fails Gate 2.3.
3. **Claim generic engine now** — Rejected: false advertising.

---

# Risks

| Risk | Severity | Mitigation |
|------|----------|------------|
| Move breaks agent tests | MEDIUM | Move tests with code; keep behavior identical |
| Partial move leaves name tokens in runtime | HIGH | Boundary test: no `gatherer`/`builder`/`forest_wolf`/`shelter_v1` in `nexus-runtime` |

---

# Rollback plan

Revert Stage A commits; restore agents module in runtime. Do not tag alpha until Stage A green.

---

# References

- `docs/releases/BASELINE_D984D9D.md` — GAP-009..011
- `docs/adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md`
- `docs/019_ROADMAP.md` — Public alpha work section

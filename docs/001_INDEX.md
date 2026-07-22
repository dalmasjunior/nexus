# Nexus Documentation Index

> **Simulate worlds. Never script stories.**

---

- Project: Nexus
- Document: 001_INDEX
- Status: Draft
- Version: 1.3
- Last Updated: 2026-07-16

---

# Welcome

Welcome to the official Nexus documentation.

## Reading trails (start here)

| Trail | Documents |
|-------|-----------|
| **5-minute** | [`../README.md`](../README.md) → [`QUICKSTART.md`](QUICKSTART.md) → [`KNOWN_LIMITATIONS.md`](KNOWN_LIMITATIONS.md) |
| **Contributor** | [`DEVELOPMENT.md`](DEVELOPMENT.md) → [`ARCHITECTURE_OVERVIEW.md`](ARCHITECTURE_OVERVIEW.md) → [`PROTOCOL.md`](PROTOCOL.md) → [`AGENTS.md`](../AGENTS.md) |
| **Constitutional** | [`000_PHILOSOPHY.md`](000_PHILOSOPHY.md) → [`003_PRINCIPLES.md`](003_PRINCIPLES.md) → [`adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md`](adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md) → deeper `00x_*.md` |

Nexus is a runtime for persistent emergent worlds.

It provides the infrastructure required to simulate living worlds where identities emerge naturally, economies evolve organically, and stories are created by players instead of scripted by developers.

Unlike traditional game engines, Nexus contains no rendering system, no physics engine and no gameplay assumptions.

It only simulates reality.

Everything else is built on top of it.

---

# Documentation Structure

The documentation is divided into four major sections.

Each section answers a different question.

```
Why?
│
├── Philosophy
├── Vision
└── Principles

What?
│
├── Architecture + ADR-0001
├── World Model
├── Entity System
├── Player Model
├── Reputation Model
└── Skills and Knowledge Model

How?
│
├── Crafting
├── Economy
├── Event Model
├── Network Protocol
├── Persistence
├── AI
├── Clients and Observers
├── Security
├── Testing
└── Creatures

When?
│
└── Roadmap
```

Every document builds upon the previous ones.

Readers are encouraged to follow the documents sequentially during the first reading.

Afterward they can be used independently as technical references.

---

# Reading Order

## Phase I — Philosophy

These documents explain why Nexus exists.

| Document | Description |
|-----------|-------------|
| 000 | Philosophy and constitutional principles |
| 001 | Documentation index |
| 002 | Project vision |
| 003 | Engineering principles |

These documents define the identity of the project.

Nothing in Nexus should contradict them.

---

## Phase II — Conceptual Model

These documents explain what Nexus is.

| Document | Description |
|-----------|-------------|
| ADR-0001 | Canonical EARST semantics |
| ADR-0002 | Living World Topology v1 (multiplayer beta) |
| 004 | Runtime architecture |
| 005 | World Model |
| 006 | Entity System |
| 007 | Player Model |
| 008 | Reputation Model |
| 009 | Skills and Knowledge Model |

At the end of this section the reader should understand every conceptual piece of the runtime.

---

## Phase III — Runtime

These documents explain how Nexus works.

| Document | Description |
|-----------|-------------|
| 010 | Crafting and Transformation Model |
| 011 | Economy Model |
| 012 | Event Model |
| 013 | Network Protocol |
| 014 | Persistence Model |
| 015 | Artificial Intelligence Model |
| 016 | Client and Observer Model |
| 017 | Security Model |
| 018 | Testing and Reality Verification Model |
| 020 | Creature Model |

This section describes implementation details and runtime behavior.

`020_CREATURES.md` defines runtime-controlled Entities for Horizon III and later evolutionary stages. It complements the Player Model and AI Model without replacing either.

Horizon IV autonomy (deterministic host Controllers for `gatherer` / `builder`, institutional deferred-credit gate, social loop without Players) is delivered in the Living World host. Generative AI remains a **Client** concern (`015`, external stubs); it does not run inside the World host process. See `019_ROADMAP.md` (Horizon IV) and `AGENTS.md`.

Horizon V: Reality Invariant Registry at [`docs/invariants/registry.toml`](invariants/registry.toml); local-workspace certification via `./scripts/certify.sh` with replay/migration corpus and explicit waivers in [`docs/certification/waivers.toml`](certification/waivers.toml); Living World Test deepen via `nexus-lwt` (growth metrics + chaos reopen; M21 still blocked — see `019` M18–M21). Multiplayer-beta geography target: proposed [`ADR-0002`](adrs/ADR-0002_LIVING_WORLD_TOPOLOGY_V1.md).

---

## Phase IV — Evolution

| Document | Description |
|-----------|-------------|
| 019 | Development roadmap |

The roadmap describes how Nexus evolves over time.

It is intentionally separated from the architectural documents.

Architecture should be stable.

Roadmaps change.

---

# Design Philosophy

Every technical decision inside Nexus must reinforce the philosophy defined in **000_PHILOSOPHY.md**.

If an implementation appears to contradict one or more of the Twelve Laws of Nexus, the implementation should be reconsidered.

Architecture serves philosophy.

Never the opposite.

---

# Audience

This documentation targets multiple audiences.

## Contributors

Developers implementing features.

---

## Architects

Engineers responsible for designing new systems.

---

## Client Developers

Developers building graphical or textual clients.

---

## AI Agents

Autonomous coding assistants capable of contributing to the project.

The documentation is intentionally structured to provide sufficient context for long-term autonomous development.

---

# Conventions

Throughout the documentation the following conventions are used.

## RFC 2119 Keywords

The words:

- MUST
- MUST NOT
- SHOULD
- SHOULD NOT
- MAY

follow RFC 2119 semantics.

They indicate normative requirements.

---

## Examples

Examples illustrate concepts.

They are not normative.

Implementations may differ provided the architectural principles remain satisfied.

---

## Diagrams

Diagrams are conceptual.

They explain relationships rather than implementation details.

---

# Architectural Decision Records

Major architectural changes MUST be documented through ADRs.

ADRs live under:

```text
docs/adrs/
```

Accepted ADRs:

| ADR | Title | Status |
|-----|-------|--------|
| ADR-0001 | Canonical EARST Semantics | Accepted |
| ADR-0002 | Living World Topology v1 (Multiplayer Beta) | Proposed |

An ADR explains:

- context
- problem
- alternatives
- decision
- consequences

Historical decisions should never be silently modified.

When an ADR defines canonical semantics for a constitutional concept, later documents MUST align with that ADR unless a superseding ADR is accepted.

---

# Minimal Glossary

| Term | Meaning |
|------|---------|
| EARST | Entity, Action, Resolution, State, Time — constitutional execution model |
| Entity | Independently identifiable participant in World Reality |
| Action | Requested change; intention, not fact |
| Resolution | Authoritative evaluation of an Action, including authorization and domain validation |
| Event | Immutable fact produced when something became true |
| Reducer | Deterministic materialization of an accepted Event into State |
| State | Current authoritative materialization of Reality |
| Time | Ordering and temporal context of World evolution |
| Living World | First application built on Nexus |
| Living World Test | Enduring laboratory World for longevity and invariant verification |
| Agent Controller | Deterministic host FSM that proposes ordinary Actions (`initiated_by: None`); not an LLM |
| External AI Client | Process outside Living World that speaks `nexus-wire` (observer or allowlisted controller) |
| Reality Invariant | Foundational truth that must remain true across Worlds (`NEXUS-INV-…` in the registry) |
| Local-workspace certification | CI/local gate for the declared invariant set (`./scripts/certify.sh`) |

`Living World Test` SHOULD NOT be shortened to `Living World` where the application and the laboratory capability could be confused.

---

# Source of Truth

When multiple documents discuss the same topic, precedence follows the hierarchy below.

```
000 Philosophy
        ↓
002 Vision
        ↓
003 Principles
        ↓
Accepted ADRs
        ↓
004 Architecture
        ↓
Domain documents
        ↓
Implementation
```

If implementation contradicts documentation, the implementation is considered incorrect.

If documentation becomes obsolete, it must be updated through an ADR when the change is architectural.

---

# Living Documents

The Nexus documentation is expected to evolve.

However, the constitutional documents should change rarely after ratification.

Stable philosophy enables stable architecture.

Stable architecture enables long-term evolution.

This index remains a living document and MAY incorporate new ADRs, glossary entries, and document references without constitutional change.

---

# The Constitution

The constitutional documents are:

- `000_PHILOSOPHY.md`
- `002_VISION.md`
- `003_PRINCIPLES.md`

Canonical EARST semantics are defined by:

- `adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md`

Living World multiplayer-beta geography is defined by:

- `adrs/ADR-0002_LIVING_WORLD_TOPOLOGY_V1.md`

Every contributor should read these documents before contributing code.

---

# Final Note

Nexus is an engineering project before it is a game project.

The runtime exists to simulate coherent worlds.

Games are merely different ways of experiencing those worlds.

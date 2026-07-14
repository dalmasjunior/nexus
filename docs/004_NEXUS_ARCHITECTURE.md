# Nexus Runtime Architecture

> **"The runtime does not execute a game. It simulates a world."**

---

- Project: Nexus
- Document: 004_NEXUS_ARCHITECTURE
- Status: Draft
- Version: 1.1
- Last Updated: 2026-07-14

---

# Abstract

This document defines the architectural model of the Nexus Runtime.

Unlike traditional game engines, Nexus is not organized around rendering, physics or gameplay.

Nexus is organized around **world simulation**.

The runtime exists to maintain a coherent, persistent and deterministic world.

Everything else — graphics, user interfaces, AI assistants, terminals, mobile applications and games — are external observers of that world.

This document introduces the **EARST Execution Model**, the **World Loop**, and the responsibilities of the runtime.

---

# Runtime Philosophy

A game engine usually asks:

> "How do we update the game?"

Nexus asks:

> "How does reality evolve?"

This distinction influences every architectural decision.

Reality is the product.

Gameplay is an interpretation of reality.

---

# Runtime Responsibilities

The Nexus Runtime has four authoritative transition responsibilities.

Authentication, transport, persistence, scheduling, and projection support these responsibilities without replacing them.

## Accept Actions

Receive intentions from external requesters and controllers.

Requesters may include:

- Players;
- AI controllers;
- automated systems;
- administrative procedures;
- future integrations.

The requester is not automatically the World Actor.

The Actor recorded for an Action is normally the Entity through which the request acts in World Reality.

The runtime MUST preserve external attribution when authorization, auditing, privacy, or accountability requires it.

---

## Validate Reality

Every requested action is validated against the current world state.

Before domain validation, the runtime verifies that the requester may submit the Action through the selected Entity.

Authorization asks:

> May this requester ask this Entity to act?

Domain validation asks:

> Does current World Reality permit the requested Action?

Examples:

Can this tree still be cut?

Does the player possess the required tool?

Is the bridge already completed?

These questions remain distinct even when one component evaluates both.

---

## Produce Events

Reality never changes directly.

Accepted Resolution produces one or more candidate domain Events when a World fact is established or changed.

Examples:

PlayerMoved

TreeCut

BridgeCompleted

RainStarted

MarketTransactionCompleted

Events describe facts.

Events never describe intentions.

Candidate Events become authoritative only through the declared commit boundary.

Ordinary rejection produces an Action Result, not automatically a World Event.

---

## Mutate World State

Accepted authoritative Events are applied to the current World State through deterministic Reducers.

The resulting state becomes the new reality.

No system is allowed to modify World State outside the accepted Event and Reducer boundary.

---

# The EARST Execution Model

Every authoritative transition inside Nexus follows the same constitutional model.

```
Entity
      │
      ▼
Action
      │
      ▼
Resolution
      │
      ▼
State
      │
      ▼
Time
```

This execution model is called the **EARST Model**.

EARST means:

```text
E — Entity
A — Action
R — Resolution
S — State
T — Time
```

It is the constitutional execution model of Nexus.

No subsystem may bypass it.

Events and Reducers are the authoritative mechanisms connecting accepted Resolution to State.

The canonical semantics are recorded in `adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md`.

---

# Entity

An Entity represents something that exists independently inside World Reality.

Examples include:

- Animals;
- trees;
- buildings;
- rivers;
- cities;
- governments;
- institutions.

An Entity has stable identity, explicit composition, lifecycle, relationships, and history where required.

Entity identity answers:

> Which persistent participant in World Reality is this?

Players, AI controllers, Clients, Accounts, and Sessions may exist outside World Reality.

They may control, observe, or request Actions through Entities without becoming those Entities.

---

# Action

Actions represent requested changes.

Actions are intentions.

Not facts.

Examples:

CutTree

Move

CraftItem

Trade

PlantSeed

Actions may succeed.

Actions may fail.

---

# Resolution

Resolution determines the authoritative outcome of an Action.

Resolution includes:

- control and authorization;
- current State and revision checks;
- domain validation;
- World Rules;
- explicit randomness where permitted;
- accepted or rejected outcome production.

Resolution must never mutate World State directly.

For the same authoritative inputs, rule versions, and explicit randomness, Resolution MUST produce the same outcome.

## Accepted Resolution

An accepted Resolution produces one or more candidate domain Events when something becomes true in World Reality.

The Event batch becomes authoritative only through commit.

## Rejected Resolution

An ordinary rejected Resolution produces an Action Result.

Example:

```text
ActionRejected
Reason: ToolMissing
```

A rejection may additionally produce:

- private Actor feedback;
- a transport response;
- a security or operational audit record;
- a domain Event only when the failed attempt itself became a World fact.

Audit records and transport responses are not World Events.

Resolution exists because Reality is authoritative.

Requesters are not.

---

# Event

Events represent facts.

An event means something actually happened.

Examples:

PlayerMoved

TreeCut

ItemCrafted

RainStarted

BuildingCollapsed

Events are immutable.

Events are append-only.

Events are never edited.

Event is not a separate letter in EARST.

Events are the immutable facts produced by accepted Resolution and consumed to materialize State.

---

# Reducer

A Reducer materializes an accepted Event into State.

Conceptually:

```text
New State = Reducer(Current State, Accepted Event)
```

A Reducer:

- MUST be deterministic;
- MUST be free of external I/O;
- MUST NOT read hidden wall-clock time;
- MUST NOT use hidden randomness;
- MUST NOT invoke AI or external services;
- MUST preserve unrelated State;
- MUST be versioned when replay semantics require it.

Reducers contain transition mechanics.

They do not decide whether an Action was authorized or valid.

---

# State

State represents the current reality.

State is always derived from previous State plus accepted Events through a Reducer.

Conceptually:

```
Reducer(Current State, Accepted Event)
    ↓
New State
```

State MUST contain every authoritative fact required to evaluate and reconstruct World behavior.

State MUST NOT depend on facts hidden outside the authoritative model.

This does not mean every observer may access every fact.

Observers receive authorized projections according to perception, privacy, security, and knowledge rules.

---

# Time

Time is an explicit dimension of the World.

Every event occurs at a specific point in world time.

Time enables:

- growth

- decay

- weather

- construction

- scheduling

Time orders and contextualizes the complete EARST transition.

It is not merely the last instruction in a processing pipeline.

A scheduled consequence is not yet an Event.

When due, it must be reevaluated through Resolution before becoming a new fact.

Systems should never depend on frame updates.

---

# The World Loop

Traditional engines implement a Game Loop.

```
Input

↓

Update

↓

Render
```

Nexus rejects this model.

Rendering does not belong to the runtime.

Instead, Nexus executes a World Loop.

```
Receive Action Request

↓

Resolution
├── Verify Control and Authorization
├── Validate Current State and Revisions
└── Apply World Rules

↓

Accepted?

├── No
│   ├── Return Action Result
│   ├── Record optional audit information
│   └── Produce a domain Event only if the attempt became a World fact
│
└── Yes
    ↓
Produce Candidate Event Batch

↓

Commit Authoritative Events

↓

Apply Events Through Reducers

↓

Materialize New World State

↓

Produce Authorized Projections

↓

Register Scheduled Consequences
```

This loop defines the evolution of reality.

Not the rendering of a game.

---

# Event Driven Simulation

Nexus is fundamentally event-driven.

If nothing changes,

the runtime performs no unnecessary work.

There is no requirement for constant world updates.

Only events move reality forward.

Scheduled consequences wake the runtime when reevaluation becomes necessary.

Examples:

Crop grows.

Weather changes.

Building finishes.

NPC arrives.

No frame-based simulation is required.

---

# World Clock

Nexus distinguishes between three notions of time.

## Wall Clock

Real-world time.

Used for networking and persistence.

---

## World Clock

The logical timeline of the simulated world.

Applications may accelerate or slow this clock.

---

## Scheduled Time

Future consequences waiting to be reevaluated through Resolution.

Examples:

Tree regrowth.

Market closing.

Crop harvest.

Building completion.

---

# Runtime Authority

Reality exists only inside the runtime.

Clients never own truth.

Clients submit actions.

The runtime validates reality.

Only committed Events applied through Reducers modify authoritative State.

This guarantees a single coherent world.

---

# Observation

The runtime does not push interfaces.

It produces authorized projections and permitted Event-derived updates.

Observers decide how to represent the Reality they are allowed to perceive.

Examples:

Graphical client

Terminal

Discord Bot

AI Agent

Logging system

Analytics

Replay system

Observers do not necessarily receive the same facts.

Perception, knowledge, privacy, and authorization constrain every projection.

Different permitted projections.

Same authoritative World.

---

# Persistence

Persistence establishes the durable authority of accepted Events.

The runtime does not persist arbitrary state changes.

It persists committed facts and the information required to recover their ordering, versions, and scheduled consequences.

Facts reconstruct history.

History reconstructs worlds.

---

# Determinism

Given:

- identical initial World State

- identical Event sequence

- identical Reducer and rule versions

The runtime must produce the same resulting world.

Determinism enables:

- replay

- debugging

- testing

- auditing

- simulation

Randomness must always be explicit.

Never hidden.

---

# Architectural Layers

The runtime is conceptually divided into four layers.

```
Applications
        │
        ▼
Transport Layer
        │
        ▼
Runtime
        │
        ▼
Domain
```

Applications communicate.

Transport delivers.

Runtime executes.

Domain defines reality.

Each layer has a single responsibility.

---

# Runtime Boundaries

The runtime owns:

- authoritative Entity transitions;

- Actions;

- Resolution;

- Event authority;

- Reducers;

- State;

- World Time;

- authorized projections.

The runtime does not own:

- rendering

- animations

- cameras

- UI

- shaders

- sound

Those belong to clients.

---

# Failure Model

Failure is part of Action processing.

Rejected actions are not exceptional.

They are ordinary Resolution outcomes.

Example:

```text
ActionRejected
Reason: ToolMissing
```

A rejection is not automatically a World Event.

It may remain private feedback, become an audit record, or produce a domain Event only when the failed attempt itself became a fact in World Reality.

Example of a World-visible failed attempt:

```text
RestrictedGateForced
```

This fact may itself become meaningful.

NPCs may react.

Players may learn.

Analytics may record it.

Failure should remain observable to the participants and operators authorized to receive it.

---

# Architectural Rules

The following rules are mandatory.

A subsystem MUST NOT mutate world state directly.

An accepted authoritative change MUST produce Events.

Events MUST be immutable.

Validation MUST NOT mutate state.

Resolution MUST distinguish authorization failure, domain rejection, and accepted outcome.

Reducers MUST be deterministic and free of external side effects.

Ordinary rejection MUST NOT automatically become a World Event.

Time MUST be explicit.

Rendering MUST remain outside the runtime.

Clients MUST NOT become authoritative.

---

# Anti-Patterns

The following patterns violate the Nexus architecture.

Direct object mutation.

Frame-driven simulation.

Rendering coupled to simulation.

Client-side game logic.

Mutable events.

Entities with hidden behavior.

Authoritative behavior depending on State hidden outside the model.

Tick-based gameplay assumptions.

---

# Relationship With Other Documents

This document defines how reality evolves.

This document depends on:

- 000_PHILOSOPHY.md
- 002_VISION.md
- 003_PRINCIPLES.md
- adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md

The following documents define what reality contains.

- 005_WORLD_MODEL.md

- 006_ENTITY_SYSTEM.md

- 007_PLAYER_MODEL.md

- 008_REPUTATION.md

- 009_SKILLS.md

---

# Final Statement

The Nexus Runtime does not execute gameplay.

It executes reality.

Gameplay emerges naturally from the interaction between Entities, Actions, Resolution, Events, Reducers, State, and Time.

This is the EARST Execution Model.
# Nexus Engineering Principles

> **"Good architecture is not measured by complexity, but by the number of futures it makes possible."**

---

- Project: Nexus
- Project: Nexus
- Document: 003_PRINCIPLES
- Status: Draft
- Version: 1.1
- Last Updated: 2026-07-14

---

# Abstract

This document defines the engineering principles that govern the implementation of Nexus.

Unlike the philosophy document, which explains why Nexus exists, these principles explain how engineering decisions should be made.

Every contribution to Nexus MUST follow these principles.

Whenever implementation and principles conflict, implementation MUST change.

---

# Relationship with the Philosophy

This document derives directly from **000_PHILOSOPHY.md**.

The Philosophy defines the constitutional laws of Nexus.

The Engineering Principles describe how those laws influence implementation.

These principles are normative.

---

# Principle 1 — The World Is The Product

The runtime exists to simulate a coherent world.

Gameplay emerges from the world.

The world must never exist merely to support gameplay mechanics.

### Rationale

Many game engines evolve by continuously adding mechanics.

Nexus evolves by improving world simulation.

New mechanics should emerge naturally from improvements in simulation.

---

# Principle 2 — Model Reality, Not Interfaces

User interfaces change.

Protocols evolve.

Clients disappear.

Reality remains.

Core systems MUST model the world itself.

They MUST NOT model how users interact with it.

### Correct

```
Player
Tree
River
Bridge
```

### Incorrect

```
InventoryScreen
CraftingWindow
HealthBar
```

Those belong to clients.

---

# Principle 3 — Every System Must Be Independent

Every subsystem must solve exactly one problem.

Examples:

- World
- Economy
- Reputation
- Crafting
- Events

Each subsystem should be understandable without reading another subsystem.

Dependencies should always point inward.

Never sideways.

---

# Principle 4 — Events Are The Language Of Reality

Nothing changes the world directly.

Everything becomes an event.

Examples:

PlayerMoved

TreeCut

ItemCrafted

BridgeCompleted

MarketTransaction

Events describe what happened.

State represents the consequence.

This separation enables:

- persistence
- replay
- auditing
- AI reasoning
- debugging

---

# Principle 5 — State Must Be Explicit

Hidden state creates bugs.

Every important piece of world state must be observable.

If a subsystem depends on information that cannot be inspected, the model is probably wrong.

---

# Principle 6 — Composition Over Hierarchies

Complex inheritance trees create rigid worlds.

Nexus prefers composition.

Capabilities should emerge by combining small components.

Not by creating specialized subclasses.

Example:

Bad

```
Tree
 ├─ OakTree
 ├─ PineTree
 └─ MagicTree
```

Better

```
Entity
 + WoodProducer
 + SeasonalGrowth
 + Flammable
```

---

# Principle 7 — Determinism First

Given the same initial world state and the same sequence of events,

the runtime should produce the same result.

Determinism simplifies:

- testing
- debugging
- replay
- distributed execution

Randomness should always be explicit.

Never hidden.

---

# Principle 8 — Runtime Authority Is Absolute

Clients express intentions.

The runtime determines outcomes.

Clients must never become authoritative.

Authority belongs to the Nexus Runtime, not to a particular deployment topology, host role, or network layout.

This guarantees a single shared reality.

---

# Principle 9 — Simplicity Before Optimization

The simplest correct implementation should always be preferred.

Performance optimization only happens after measurement.

Premature optimization reduces flexibility.

---

# Principle 10 — Optimize For Evolution

Every system should assume future change.

The objective is not to predict the future.

The objective is to make future changes inexpensive.

Questions to ask:

- Can this system grow?

- Can it be replaced?

- Can it evolve independently?

---

# Principle 11 — Data Is More Valuable Than Logic

Business rules evolve.

Historical data does not.

Whenever possible,

store facts.

Derive conclusions later.

Example:

Store:

```
PlayerCutTree
```

instead of

```
WoodcuttingXP += 5
```

Facts outlive algorithms.

---

# Principle 12 — Time Is A First-Class Concept

Time is part of the world.

Everything should be capable of evolving over time.

Examples:

- crops grow

- buildings decay

- weather changes

- markets fluctuate

Time should never be simulated only while players are online.

---

# Principle 13 — AI Is Another Citizen

Artificial intelligence is not a privileged system.

NPCs operate under the same world rules as players.

AI consumes world events.

AI never bypasses simulation.

---

# Principle 14 — Generic Before Specific

Whenever designing a system,

ask:

Can this solve a broader problem?

If yes,

prefer the generic abstraction.

Example:

Instead of:

```
FishingSkill
```

consider

```
ResourceExtractionCapability
```

The latter enables many future systems.

---

# Principle 15 — Every Feature Must Increase Emergence

Before implementing any feature,

ask:

"What new stories become possible because of this?"

If the answer is:

"None."

The feature probably should not exist.

---

# Decision Checklist

Before merging any feature, verify:

- Does it respect the Twelve Laws of Nexus?

- Does it increase world coherence?

- Does it increase meaningful interaction?

- Does it reduce unnecessary complexity?

- Can it be composed with existing systems?

- Is the state explicit?

- Does it improve long-term extensibility?

---

# Anti-Patterns

The following patterns should be avoided.

## Gameplay First

Creating mechanics before understanding their world implications.

---

## Hidden Rules

Logic that cannot be inferred from observable world state.

---

## Special Cases

Entities receiving unique treatment without architectural justification.

---

## God Objects

Objects responsible for unrelated concerns.

---

## Premature Distribution

Splitting the runtime before scalability demands it.

---

## UI Driven Design

Allowing interface requirements to shape world simulation.

Interfaces adapt.

The world does not.

---

# Final Principle

The quality of Nexus should not be measured by how many systems it contains.

It should be measured by how many different worlds those systems are capable of creating.
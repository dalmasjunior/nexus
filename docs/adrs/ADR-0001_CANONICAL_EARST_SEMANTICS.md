# ADR-0001 — Canonical EARST Semantics

> **"Intentions request change. Resolution decides what may become fact."**

---

- Project: Nexus
- Document: ADR-0001_CANONICAL_EARST_SEMANTICS
- Status: Accepted
- Version: 1.0
- Decision Date: 2026-07-14

---

# Context

The initial Nexus documents used the name `EARST` for the constitutional execution model but did not define every letter consistently.

`004_NEXUS_ARCHITECTURE.md` described a sequence beginning with Identity and containing Validation and Event.

Later documents described the model through Entity, Action, Event, State, and Time.

This created ambiguity about:

- whether Identity or Entity is the first dimension;
- the meaning of the letter `R`;
- whether authorization and validation are stages or supporting mechanisms;
- whether every rejected Action produces an Event;
- where deterministic State mutation occurs;
- whether Time is a final pipeline step or a dimension spanning World evolution.

The runtime implementation requires one canonical interpretation.

---

# Decision

EARST means:

```text
E — Entity
A — Action
R — Resolution
S — State
T — Time
```

EARST is the constitutional model through which authoritative World Reality evolves.

Its dimensions are related, but they are not merely five sequential function calls.

---

# Entity

An Entity is an independently identifiable participant in World Reality.

Identity is a stable property of an Entity.

Identity is not a separate EARST stage.

External Players, AI controllers, Clients, Sessions, and integrations may request or control Actions without becoming World Entities themselves.

The World Actor recorded for an Action is normally an Entity.

---

# Action

An Action is an immutable request for change.

It represents intention, not fact.

An Action identifies:

- the World scope;
- the acting Entity when applicable;
- the requested operation;
- the supplied parameters;
- the control and authorization context;
- causation, correlation, and idempotency information where required.

---

# Resolution

Resolution determines the authoritative outcome of an Action.

Resolution includes distinct gates:

```text
Control and authorization
        ↓
Current State and revision checks
        ↓
Domain validation
        ↓
World Rules
        ↓
Accepted or Rejected outcome
```

Authorization asks:

> May this requester submit this Action through this Entity?

Domain validation asks:

> Does current World Reality permit this Action?

These questions MUST remain distinguishable even when one runtime component evaluates both.

Resolution MUST be deterministic for the same authoritative inputs, rule versions, and explicit randomness.

---

# Accepted Resolution

An accepted Resolution produces one or more candidate domain Events when a World fact is established or changed.

The Event batch becomes authoritative only through the declared commit boundary.

An Event is an immutable record of a fact.

Event is not a separate letter in EARST. Events are the durable facts produced by accepted Resolution and consumed to materialize State.

---

# Rejected Resolution

An ordinary rejected Action produces an Action Result.

It does not automatically produce a domain Event.

A rejected Resolution may additionally produce:

- private Actor feedback;
- a transport response;
- a security or operational audit record;
- a domain Event only when the failed attempt itself became a fact inside World Reality.

Audit records and transport responses MUST NOT be confused with World Events.

When a failed attempt becomes a World fact, the Event SHOULD use domain language that describes what occurred rather than a generic technical rejection name.

---

# Reducer

Accepted authoritative Events are materialized into State through Reducers.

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
- MUST be versioned when historical replay semantics require it.

No authoritative subsystem may mutate State outside the accepted Event and Reducer boundary.

---

# State

State is the current materialization of authoritative World Reality.

State MUST contain every fact required to evaluate and reconstruct authoritative behavior.

This does not mean every observer may access every fact.

Observers receive authorized projections of State and Events according to perception, privacy, security, and knowledge rules.

---

# Time

Time orders and contextualizes World evolution.

Time is not merely the last instruction in an Action-processing pipeline.

It participates in:

- Event ordering;
- duration;
- expiry;
- scheduling;
- causality;
- recovery;
- decay and growth;
- long-running Processes.

A scheduled consequence is not yet an Event.

When it becomes due, it MUST be reevaluated through authoritative Resolution before any new fact is accepted.

---

# Canonical Processing Flow

```text
External requester or controller
        ↓
Entity-scoped Action
        ↓
Resolution
    ├── Rejected
    │     ├── Action Result
    │     ├── optional audit record
    │     └── optional domain Event when the attempt became a World fact
    │
    └── Accepted
          ↓
      Candidate Event batch
          ↓
      Authoritative commit
          ↓
      Deterministic Reducer
          ↓
      New State
          ↓
      Authorized projections

Time orders, constrains, and contextualizes the complete flow.
```

---

# Terminology Consequences

The canonical terms are:

| Term | Meaning |
|---|---|
| Entity | Independently identifiable participant in World Reality |
| Identity | Stable continuity property of an Entity or external participant |
| Requester | External participant asking the runtime to process an Action |
| Controller | External participant authorized to request Actions through an Entity |
| Actor | World Entity attributed with the Action |
| Action | Requested change |
| Resolution | Authoritative evaluation and outcome of an Action |
| Event | Immutable fact produced when something became true |
| Reducer | Pure deterministic materialization of an Event into State |
| State | Current authoritative materialization of Reality |
| Time | Ordering and temporal context of World evolution |

---

# Living World Terminology

The following names are also canonical:

| Term | Meaning |
|---|---|
| Living World | The first application built on Nexus |
| Living World Test | The enduring laboratory World used for continuous longevity and invariant verification |

`Living World Test` SHOULD NOT be shortened to `Living World` where the application and the test capability could be confused.

---

# Consequences

- `004_NEXUS_ARCHITECTURE.md` becomes the primary architectural expression of this decision.
- Entity replaces Identity as the first EARST dimension.
- Authorization and domain validation remain distinct inside Resolution.
- Event production and State mutation become explicitly separated by the commit and Reducer boundaries.
- Rejected Actions no longer automatically become World Events.
- Observer access is expressed through authorized projections rather than universal Event publication.
- Scheduled consequences remain intentions for future reevaluation, not facts from the future.
- Testing MUST verify Resolution, Event commit, Reducer determinism, State invariants, and temporal behavior separately.

---

# Rejected Alternatives

## Identity as the First Dimension

Rejected because Identity is a property of an Entity and because external identity concepts do not necessarily exist inside World Reality.

## Event as the `R` Dimension

Rejected because the name would remain unexplained and because rejected Actions require authoritative outcomes without necessarily producing Events.

## Every Rejection Produces a World Event

Rejected because transport failures, authorization denial, and ordinary invalid intentions are not automatically facts visible inside the World.

## Direct State Mutation After Validation

Rejected because it weakens replay, auditing, deterministic testing, and historical reconstruction.

---

# Compliance

Future architecture, schemas, code, tests, and ADRs MUST use this canonical interpretation of EARST unless a later accepted ADR explicitly supersedes this decision without violating the constitutional documents.

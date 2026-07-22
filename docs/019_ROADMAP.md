# Nexus Development Roadmap

> **"The shortest path to a living world is not to build everything. It is to build the smallest reality that can continue without us."**

---

* Project: Nexus
* Document: 019_ROADMAP
* Status: Draft
* Version: 1.2
* Last Updated: 2026-07-16

---

# Abstract

This document defines the development roadmap for the Nexus Runtime.

The roadmap translates the philosophy, principles, models, invariants, and architectural boundaries established in the previous documents into an executable implementation sequence.

Nexus is intended to support persistent living worlds containing:

* stable Entities;
* Actions;
* immutable Events;
* authoritative State;
* World Time;
* autonomous processes;
* human Players;
* artificial agents;
* emergent Skills;
* reputation;
* crafting;
* economy;
* multiple Clients;
* long-running history.

Attempting to implement all of these systems simultaneously would almost certainly produce an incomplete, fragile, and abandoned engine.

The roadmap therefore follows one central rule:

> Every milestone must produce a coherent, testable, usable runtime that remains valuable even if development stops immediately afterward.

The first objective is not to build a complete MMORPG.

The first objective is to prove that Nexus can host one small persistent reality.

That reality must:

* possess stable identity;
* accept Actions;
* produce Events;
* reconstruct State;
* advance through Time;
* survive restart;
* remain observable through a headless Client;
* continue without connected Players;
* preserve its invariants.

Only after that foundation is proven should the runtime expand toward richer worlds.

The roadmap is organized around vertical capabilities rather than isolated technical layers.

Each major phase must cross the complete EARST lifecycle:

```text id="rdm01"
Entity
    ↓
Action
    ↓
Resolution
    ↓
State
    ↓
Time
```

Accepted Events and Reducers connect Resolution to State. They are mechanisms, not a separate EARST letter.

A subsystem is not considered implemented merely because its types, database tables, or protocol messages exist.

It is implemented only when it participates coherently in a persistent World.

---

# Scope

This document defines:

* development strategy;
* milestone sequence;
* implementation phases;
* vertical slices;
* exit criteria;
* architectural gates;
* technical risk reduction;
* Reality Invariant adoption;
* documentation governance;
* prototype boundaries;
* minimum viable runtime;
* minimum viable World;
* Client progression;
* AI adoption;
* scaling strategy;
* operational readiness;
* release stages;
* long-term evolution.

This document does not define:

* exact calendar deadlines;
* team size commitments;
* commercial launch strategy;
* final application content;
* visual art production;
* fundraising;
* marketing;
* community management;
* application-specific balance;
* one mandatory deployment provider;
* final monetization.

Those concerns may be documented separately.

---

# Core Position

Nexus must be built as a sequence of surviving realities.

The prohibited approach is:

```text id="rdm02"
Build ECS
Build Networking
Build Database
Build AI
Build Crafting
Build Economy
Build Client
Integrate Everything Later
```

This creates many technically interesting components without proving that they form a coherent World.

The preferred approach is:

```text id="rdm03"
Create one persistent Entity
    ↓
Allow one Action
    ↓
Commit one Event
    ↓
Reconstruct one State
    ↓
Advance one consequence through Time
    ↓
Observe it through one Client
    ↓
Prove the invariants
    ↓
Expand the World
```

Every phase must preserve the architecture already proven by previous phases.

---

# Roadmap Principles

The implementation roadmap follows twelve execution principles.

---

# 1. Build Vertically

Every meaningful milestone SHOULD include:

* domain model;
* Action;
* validation;
* Event;
* persistence;
* State transition;
* projection;
* Client interaction;
* tests.

A feature that exists only in one layer is incomplete.

---

# 2. Preserve the Laws From the Beginning

The Twelve Laws of Nexus are not future aspirations.

They apply to the first line of authoritative runtime code.

Temporary architecture that violates the Laws tends to become permanent architecture.

---

# 3. Prefer One Correct World Over Many Features

One stable World with:

* one region;
* ten Entities;
* one resource;
* one Process;

is more valuable than fifty disconnected feature prototypes.

---

# 4. Make History Authoritative Early

Event identity, Event versioning, Stream revisions, Action idempotency, and replay MUST exist before economic or social complexity is introduced.

Retrofitting historical integrity after launch is significantly harder than implementing it at the foundation.

---

# 5. Keep the Runtime Headless

The first Client should be textual or programmatic.

A graphical Client MUST NOT become a prerequisite for runtime progress.

---

# 6. Separate Product From Runtime

Nexus is the runtime.

A Living World application is one consumer of Nexus.

Application-specific concepts SHOULD not silently become universal runtime assumptions.

---

# 7. Delay Distribution Until Semantics Are Proven

The early runtime SHOULD prefer a modular monolith or similarly cohesive deployment.

Distribution is introduced only when:

* consistency boundaries are understood;
* performance evidence requires it;
* failure semantics are tested;
* ownership of authoritative execution is explicit.

---

# 8. Delay AI Until the World Exists Without AI

The runtime must simulate coherent Reality using deterministic rules before artificial agents are introduced.

AI must enter an existing World.

The World must not depend on AI to exist.

---

# 9. Build Testing With the Feature

Every subsystem must introduce or extend Reality Invariants.

Testing is not a stabilization phase after implementation.

---

# 10. Optimize From Evidence

Performance work should follow:

* profiling;
* Event-volume measurements;
* projection latency;
* replay duration;
* memory growth;
* simulation results.

Hypothetical scale must not force premature complexity.

---

# 11. Preserve Replaceability

Storage, transport, Client, AI provider, and deployment architecture should remain replaceable behind stable conceptual boundaries.

---

# 12. End Every Phase With a Living Artifact

Every phase must produce something that can be:

* started;
* observed;
* tested;
* replayed;
* demonstrated;
* continued.

---

# Development Horizons

The roadmap is divided into five horizons.

```text id="rdm04"
Horizon I
Prove Reality

Horizon II
Prove Persistence

Horizon III
Prove Society

Horizon IV
Prove Living Autonomy

Horizon V
Prove Scale and Longevity
```

Each horizon contains multiple milestones.

---

# Horizon I — Prove Reality

The objective of Horizon I is to demonstrate the complete EARST lifecycle inside one process.

At the end of this horizon, Nexus must host a minimal deterministic World.

---

# Milestone 0 — Repository and Engineering Foundation

## Objective

Establish a repository structure that supports the architectural boundaries without introducing unnecessary deployment complexity.

## Deliverables

Suggested initial workspace:

```text id="rdm05"
nexus/
├── Cargo.toml
├── crates/
│   ├── nexus-core/
│   ├── nexus-domain/
│   ├── nexus-runtime/
│   ├── nexus-events/
│   ├── nexus-testing/
│   └── nexus-cli/
├── apps/
│   └── living-world/
├── docs/
└── tests/
```

The exact structure MAY evolve.

Conceptual responsibilities must remain clear.

## Initial Engineering Decisions

The first implementation SHOULD establish:

* Rust workspace;
* formatting;
* linting;
* dependency policy;
* error conventions;
* tracing;
* test commands;
* continuous integration;
* semantic versioning policy;
* Architecture Decision Record directory;
* documentation checks.

## Required Commands

The repository SHOULD expose simple commands such as:

```text id="rdm06"
cargo build
cargo test
cargo clippy
cargo fmt --check
```

Additional project commands MAY wrap these operations.

## Exit Criteria

Milestone 0 is complete when:

* the workspace compiles;
* CI runs the basic quality gates;
* one crate can depend on another through intended boundaries;
* documentation is version-controlled;
* one Architecture Decision Record is accepted (`adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md` already satisfies this requirement);
* no application-specific graphical dependency exists.

---

# Milestone 1 — Identity and World Bootstrap

## Objective

Create the first authoritative World and Entity identities.

## Required Concepts

* World ID;
* Entity ID;
* Event ID;
* Action ID;
* Stream ID;
* World metadata;
* World lifecycle;
* Entity lifecycle.

## Minimal World

The first World may contain:

* one World;
* one Boundary;
* one Entity;
* one World clock;
* no networking;
* no external database.

## Required Actions

```text id="rdm07"
CreateWorld
CreateEntity
```

## Required Events

```text id="rdm08"
WorldCreated
EntityCreated
```

## Required State

The runtime must materialize:

* World identity;
* Entity existence;
* Entity lifecycle;
* Entity location or initial Boundary;
* current revisions.

## Required Invariants

```text id="rdm09"
World identity is stable.

Entity identity is unique within its defined scope.

A created Entity is historically referenceable.

An Entity cannot exist before its creation Event.
```

## Exit Criteria

Milestone 1 is complete when:

* a World can be created through an Action;
* creation produces immutable Events;
* State can be rebuilt from those Events;
* duplicate Action submission does not create duplicate Worlds or Entities;
* the World can be printed through a simple CLI projection.

---

# Milestone 2 — Minimal EARST Execution

## Objective

Prove that one existing Entity can request a meaningful World change.

## Initial Domain Action

A simple movement Action is recommended.

```text id="rdm10"
MoveEntity
```

## Initial Domain Events

```text id="rdm11"
EntityMoved
ActionRejected
```

`ActionRejected` should become a domain Event only where the attempt itself becomes a World fact.

Ordinary rejection may remain an Action result.

## Initial Topology

Milestone 2 proved movement on a minimal graph:

```text id="rdm12"
Boundary: village
Boundary: forest

Connection:
village ↔ forest
```

For the multiplayer beta target geography (two settlements, biomes, richer seed), see proposed [`ADR-0002`](adrs/ADR-0002_LIVING_WORLD_TOPOLOGY_V1.md) (`millford` / `haven` / forests / river / quarry / …). Legacy `village`↔`forest` remains valid for existing journals until an explicit migration.

## Validation

Movement must validate:

* Entity exists;
* Actor controls Entity;
* source Boundary matches current State;
* connection exists;
* destination is valid;
* expected revision is current.

## Required Tests

* valid movement;
* invalid destination;
* stale revision;
* duplicate Action;
* movement of nonexistent Entity;
* movement without authority;
* replay.

## Exit Criteria

Milestone 2 is complete when:

* the CLI submits a structured movement Action;
* the runtime validates it;
* an Event is committed;
* State changes through a Reducer;
* the CLI receives a projection of the new location;
* complete replay reconstructs the same location;
* no direct State mutation is used.

---

# Milestone 3 — World Time and Scheduled Consequence

## Objective

Prove that the World can evolve through Time without direct Player action.

## Minimal Scheduled Process

A simple regrowth or maturation process is recommended.

Example:

```text id="rdm13"
TreeCut
    ↓
TreeRegrowthScheduled
    ↓
TreeRegrowthEvaluated
    ↓
TreeRegrew
```

Alternatively:

```text id="rdm14"
ResourceCollected
    ↓
ResourceRespawnEvaluationScheduled
```

## Required Concepts

* World Time;
* schedule identity;
* due time;
* scheduled evaluation;
* cancellation;
* reevaluation;
* time-driven Event.

## Required Invariant

```text id="rdm15"
A schedule is not a future fact.

Due consequences are reevaluated against current Reality.
```

## Exit Criteria

Milestone 3 is complete when:

* a scheduled consequence survives in runtime State;
* World Time advances independently of rendering;
* due evaluation may produce different outcomes based on current State;
* no connected Client is required;
* replay reproduces the same schedule and result;
* duplicate schedule execution is prevented.

---

# Horizon I Completion Gate

Horizon I is complete only when Nexus can demonstrate:

```text id="rdm16"
Create World
Create Entity
Move Entity
Perform timed Action
Commit Events
Rebuild State
Print observer projection
Verify Reality Invariants
```

This is the first true Nexus Runtime.

It is small.

It is not trivial.

It proves Reality.

---

# Horizon II — Prove Persistence

The objective of Horizon II is to ensure the World survives infrastructure lifecycle.

At the end of this horizon, Nexus must stop, restart, reconstruct, and continue the same World.

---

# Milestone 4 — Durable Event Store

## Objective

Persist authoritative Event history outside process memory.

## Initial Storage Strategy

A single-node relational database is recommended for the initial implementation.

Possible choices include:

* PostgreSQL;
* SQLite for local development and deterministic tests.

The conceptual architecture MUST not depend on a particular database.

## Required Persistence

* Event envelopes;
* Event payloads;
* Stream revisions;
* World identity;
* Action idempotency;
* commit position;
* recorded time;
* rule version;
* schema version.

## Required Operations

```text id="rdm17"
Append Event Batch
Read Stream
Read World History
Resolve Action Outcome
Check Expected Revision
```

## Required Tests

* append success;
* duplicate Event ID;
* stale revision;
* atomic batch failure;
* process crash after commit;
* process crash before commit;
* duplicate Action after restart;
* Event schema round trip.

## Exit Criteria

Milestone 4 is complete when:

* the process can terminate after accepting Actions;
* the same World can restart from durable Events;
* no acknowledged Event disappears;
* duplicate retries after restart remain safe;
* Event ordering and identity remain stable.

---

# Milestone 5 — Snapshots and Reconstruction

## Objective

Accelerate World loading without replacing authoritative history.

## Required Features

* Snapshot identity;
* Snapshot scope;
* included Event position;
* schema version;
* integrity metadata;
* Snapshot creation;
* Snapshot validation;
* fallback to prior Snapshot;
* replay after Snapshot.

## Required Verification

```text id="rdm18"
Replay from beginning
==
Load Snapshot and replay remaining Events
```

## Exit Criteria

Milestone 5 is complete when:

* Snapshots accelerate reconstruction;
* corrupt Snapshot is detected;
* earlier Snapshot or full replay can recover;
* canonical State hashes match;
* Snapshots are never treated as Events.

---

# Milestone 6 — Persistent Scheduling and Recovery

## Objective

Ensure future World consequences survive downtime.

## Required Features

* durable schedule repository;
* due schedule query;
* schedule status;
* schedule cancellation;
* overdue recovery;
* catch-up policy;
* idempotent evaluation.

## Downtime Test

The runtime must:

1. persist a future schedule;
2. stop before the due time;
3. remain offline while the due time passes;
4. restart;
5. detect the overdue evaluation;
6. reevaluate current Reality;
7. commit exactly one valid outcome.

## Exit Criteria

Milestone 6 is complete when:

* no in-memory-only schedule can alter authoritative Reality;
* downtime behavior is explicit;
* overdue schedules recover;
* no duplicate consequence is produced;
* World Time semantics are preserved.

---

# Milestone 7 — Observer Projection and Protocol Boundary

## Objective

Expose the World through a stable observer-oriented protocol.

## Initial Protocol

The first public protocol may use:

* WebSocket;
* JSON;
* one protocol version;
* structured request and response envelopes.

These are implementation choices, not conceptual dependencies.

## Required Message Types

```text id="rdm19"
protocol.hello
session.open
action.submit
action.result
query.execute
subscription.create
projection.snapshot
projection.delta
error.response
```

## Required Observer Model

* Observer identity;
* Observer context;
* embodied Lens;
* projection revision;
* visibility filter;
* subscription cursor.

## Initial Client

The terminal Client becomes a protocol Client rather than an in-process caller.

## Exit Criteria

Milestone 7 is complete when:

* the runtime remains headless;
* the CLI connects through the protocol;
* Actions use stable identity;
* lost responses can be resolved;
* projections identify revision;
* reconnect can resynchronize;
* hidden internal State is not exposed by default.

---

# Horizon II Completion Gate

Horizon II is complete when the runtime can:

* restart without losing Reality;
* rebuild from Events;
* load from Snapshot;
* recover scheduled consequences;
* serve a remote terminal Client;
* resolve uncertain Action outcomes;
* maintain observer-specific projections.

At this point, Nexus possesses persistent World continuity.

---

# Horizon III — Prove Society

The objective of Horizon III is to prove that Entities can produce meaningful social and economic consequences without classes or scripted quests.

---

# Milestone 8 — Player and Control Model

## Objective

Introduce human participation without making Players identical to Entities.

## Required Concepts

* Account integration boundary;
* Player identity;
* Persona;
* Session;
* control relationship;
* control grant;
* control revocation;
* Observer;
* multiple Clients.

## Required Actions and Events

```text id="rdm20"
CreatePlayer
CreatePersona
GrantEntityControl
RevokeEntityControl
TransferEntityControl
```

Possible Events:

```text id="rdm21"
PlayerCreated
PersonaCreated
EntityControlGranted
EntityControlRevoked
```

## Required Tests

* Player reconnect;
* multiple Clients;
* unauthorized Entity selection;
* revoked control;
* shared control policy;
* AI-to-human control transfer;
* Player departure without Entity deletion.

## Exit Criteria

Milestone 8 is complete when:

* a Player can control an Entity;
* connection identity remains separate;
* control survives reconnect where intended;
* revocation takes immediate effect;
* the Entity remains after Session termination.

---

# Milestone 9 — Resource and Crafting Vertical Slice

## Objective

Implement the first complete transformation chain.

## Recommended Vertical Slice

```text id="rdm22"
Tree
    ↓
Wood Collected
    ↓
Wood Processed
    ↓
Simple Structure Built
```

Possible product:

* shelter;
* bridge;
* workbench;
* storage box.

## Required Concepts

* Material Batch;
* Recipe Knowledge;
* Technique;
* Tool;
* Crafting Process;
* intermediate product;
* contribution;
* outcome quality;
* waste;
* provenance.

## Minimum Process

The first Process SHOULD:

* take World Time;
* consume materials;
* permit interruption;
* survive restart;
* record contributor;
* produce a persistent output Entity;
* expose output provenance.

## Required Invariants

```text id="rdm23"
Consumed materials cannot be consumed twice.

Output cannot exist before completion Event.

Process cannot complete twice.

Cancellation does not silently restore transformed materials.

Provenance references valid contributing facts.
```

## Exit Criteria

Milestone 9 is complete when:

* a Player can acquire Knowledge;
* gather material;
* start a Process;
* disconnect;
* return later;
* observe Process completion or interruption;
* inspect the resulting Entity history.

---

# Milestone 10 — Emergent Skills

## Objective

Prove progression without XP, classes, or fixed professions.

## Initial Skill Domain

Construction or woodworking is recommended because it connects directly to the crafting slice.

## Required Features

* Knowledge Units;
* Practice evidence;
* material familiarity;
* Technique identity;
* contextual capability projection;
* teaching or observation;
* outcome-based proficiency.

## Required Behavior

Two Entities performing the same Recipe under different:

* Knowledge;
* Practice;
* tool condition;
* materials;
* environment;

may produce different outcomes.

## Prohibited Implementation

```text id="rdm24"
woodworking_level += 1
```

as the foundational progression record.

## Exit Criteria

Milestone 10 is complete when:

* capability derives from historical evidence;
* one Entity can teach another;
* observation alone does not grant mastery;
* practice affects meaningful outcome dimensions;
* the World can explain why one Entity is more capable.

---

# Milestone 11 — Reputation and Public Memory

## Objective

Allow communities and institutions to interpret historical evidence.

## Initial Reputation Contexts

Recommended initial contexts:

* reliability;
* construction quality;
* contract fulfillment.

## Required Features

* observer-specific reputation policy;
* evidence provenance;
* direct and indirect evidence;
* confidence;
* public and private projections;
* recognition;
* conflicting interpretations.

## Initial Institution

A Builders Guild or local settlement may maintain a reputation policy.

## Required Behavior

The same completed or abandoned construction Process may produce different interpretations for:

* customer;
* guild;
* settlement;
* rival;
* contributor.

## Exit Criteria

Milestone 11 is complete when:

* reputation is derived from Events;
* no universal score is authoritative;
* evidence can be explained;
* unknown is distinct from neutral;
* private reputation remains private;
* policy change can produce a new projection without rewriting history.

---

# Milestone 12 — Minimal Economy

## Objective

Create exchange driven by ownership, local supply, and negotiated value.

## Initial Economic Features

* explicit ownership;
* possession;
* transfer;
* barter;
* Offers;
* Contracts;
* one optional currency;
* local Market;
* historical prices;
* delivery obligation.

## Recommended Initial Loop

```text id="rdm25"
Entity A produces wood.
Entity B produces tools.
A and B exchange goods.
A later commissions construction.
```

## Required Invariants

* no double spending;
* no duplicated ownership;
* no Order overfill;
* no output without production;
* no currency issuance without source;
* Contract fulfillment derives from Events.

## Exit Criteria

Milestone 12 is complete when:

* barter works without currency;
* a local Market exposes Offers;
* prices are proposals or historical outcomes;
* one deferred payment creates debt;
* one default becomes reputation evidence;
* logistics or location affects trade.

---

# Horizon III Completion Gate

Horizon III is complete when a Player can:

1. enter a persistent World;
2. control an Entity;
3. learn or discover a Technique;
4. gather materials;
5. create a persistent structure;
6. gain contextual reputation;
7. exchange value with another Entity;
8. leave;
9. return;
10. observe consequences that continued during absence.

This is the first minimal Living World product.

---

# Minimum Viable World

The **Minimum Viable World**, or MVW, is reached at the end of Horizon III.

It is intentionally smaller than a traditional MMORPG.

The MVW SHOULD contain:

* one region;
* several connected Boundaries;
* persistent World Time;
* human-controlled Entities;
* deterministic automated Entities;
* one resource chain;
* one crafting chain;
* one institution;
* one reputation context;
* one local Market;
* one currency or barter system;
* one long-running Process;
* one terminal Client;
* one web or simple visual observer Client;
* complete replay.

The MVW does not require:

* large map;
* combat;
* classes;
* hundreds of items;
* procedural universe;
* advanced AI;
* three-dimensional graphics;
* global economy;
* guild wars;
* thousands of concurrent Players.

The objective is not content volume.

The objective is persistent causal depth.

---

# Horizon IV — Prove Living Autonomy

The objective of Horizon IV is to allow the World to produce meaningful activity and history without continuous human control.

## Implementation status (workspace)

Delivered in `living-world` / `nexus-runtime` (2026-07):

* M13 — deterministic Agent Controllers (`gatherer`, `builder`; `NEXUS_AGENTS`);
* M14 — `builders_guild` deferred-credit stance gate + private `guild_record` notes;
* M15/M16 — external AI Client stubs behind host flags (default off; no LLM in-process);
* M17 + gate — social autonomy loop; test `horizon_iv_autonomy_without_players`.

Constitutional constraint preserved: AI never runs inside the Living World host — only as external Clients.

---

# Milestone 13 — Deterministic Agents

## Objective

Introduce autonomous Entities through deterministic controllers before introducing generative AI.

## Initial Agents

Possible roles include:

* gatherer;
* transporter;
* merchant;
* maintenance worker;
* institutional clerk.

## Required Features

* controller identity;
* goal State;
* Action policy;
* scheduled decisions;
* control relationship;
* fallback;
* bounded Action frequency.

## Exit Criteria

Milestone 13 is complete when:

* agents act through ordinary Actions;
* agents cannot publish Events;
* agents continue without Players;
* decisions are reproducible;
* agent failure does not stop the World;
* human control can replace agent control.

---

# Milestone 14 — Institutional Continuity

## Objective

Allow collective Entities to operate beyond individual participants.

## Initial Institution

A settlement, guild, or Market institution may manage:

* membership;
* treasury;
* records;
* responsibilities;
* public projects.

## Required Features

* institution identity;
* membership;
* governance relationship;
* institutional Knowledge;
* treasury;
* obligations;
* decision process;
* persistent memory.

## Exit Criteria

Milestone 14 is complete when:

* an institution survives member departure;
* authority derives from explicit governance;
* institutional records remain distinct from individual Knowledge;
* institutional Actions produce ordinary Events;
* no AI or administrator bypass is required.

---

# Milestone 15 — AI Observer

## Objective

Introduce AI first as a non-authoritative observer.

## Initial AI Capabilities

* summarize public Events;
* generate regional history;
* explain causal chains;
* answer questions from permitted projections;
* produce narrative descriptions.

## Prohibited Capabilities

The first AI integration MUST NOT:

* control Entities;
* transfer assets;
* create Events;
* receive complete World State;
* perform administrative Actions.

## Required Tests

* prompt injection;
* private data leakage;
* hallucinated Event containment;
* provider outage;
* replay independence;
* context versioning.

## Exit Criteria

Milestone 15 is complete when:

* AI summaries cite or reference supporting Event identities internally;
* generated language remains derived;
* provider failure does not affect World execution;
* private projections remain protected;
* no AI output can become fact directly.

---

# Milestone 16 — AI-Controlled Entity

## Objective

Allow one AI controller to operate one bounded Entity.

## Recommended Initial Role

A low-risk merchant, guide, or historian is preferable to:

* governor;
* banker;
* administrator;
* military commander.

## Required Controls

* Action allowlist;
* parameter bounds;
* budget;
* rate limit;
* model version;
* prompt version;
* Decision Trace;
* fallback policy;
* human takeover;
* tool authorization.

## Required Tests

* invalid structured output;
* stale context;
* repeated rejection loop;
* hidden Knowledge;
* unauthorized trade;
* prompt injection;
* provider timeout;
* model replacement;
* human control transfer.

## Exit Criteria

Milestone 16 is complete when:

* the AI acts only through validated Actions;
* its Entity uses authoritative Skills and Knowledge;
* it can fail without corrupting Reality;
* all significant decisions remain attributable;
* the World continues when the AI is unavailable.

---

# Milestone 17 — Social Autonomy

## Objective

Allow autonomous Entities to form persistent relationships, obligations, and local history.

## Possible Features

* negotiation;
* employment;
* teaching;
* Contracts;
* institutional membership;
* public projects;
* rumor propagation;
* local reputation;
* resource competition.

## Exit Criteria

Milestone 17 is complete when:

* autonomous Actors produce meaningful Events without scripted quests;
* relationships persist;
* institutions react to evidence;
* Players may encounter consequences they did not initiate;
* history can be summarized from Events.

---

# Horizon IV Completion Gate

Horizon IV is complete when the World can continue generating coherent social and economic activity for a significant period with no connected Players.

The World must not merely advance timers.

It must:

* gather;
* produce;
* exchange;
* maintain;
* teach;
* decide;
* fail;
* recover;
* remember.

---

# Horizon V — Prove Scale and Longevity

The objective of Horizon V is to evolve Nexus from a proven runtime into a platform capable of hosting larger and longer-lived Worlds.

## Implementation status (workspace)

Delivered (2026-07):

* M18 — Reality Invariant Registry at `docs/invariants/registry.toml` (10 foundational IDs); loader/validation in `nexus-testing`;
* M19 — **local-workspace certification complete** via `./scripts/certify.sh`:
  * compile / static / unit+reducer tests / docs / registry gates;
  * replay corpus with matching `canonical_state_hash` values;
  * identity migration (`sqlite_identity_reopen` + schema/protocol versions);
  * explicit stage waivers in `docs/certification/waivers.toml` (property / performance / chaos);
  * enriched `target/certification/report.json` (`artifact_hash`, replay hashes, migrations, waivers, invariant gates).
* M20 — **Living World Test deepen (still not roadmap-scale)**:
  * `AgentController` shared in `nexus-runtime`;
  * lab CLI `nexus-lwt` (`seed` / `tick` / `verify` / `run`);
  * durable journal under `NEXUS_LWT_DATA_DIR` (default `data/living-world-test`);
  * seed load: extra Trees, forest Creature, `trader` + laborers, gatherer/builder;
  * `run`: mid-lab chaos kill/reopen + continued ticks;
  * `lab-report.json`: entity/schedule counts, `journal_bytes`, tick/verify timings, chaos/recovery;
  * verify: invariant scan + full replay hash + snapshot presence + recovery reopen;
  * wired into `./scripts/certify.sh` (CI data dir `target/living-world-test-ci`, `--count 50`).

`local-workspace` is **not** full “World Certified” production status. M20 lab is small-scale (not 1k Entities).

M20 exit drills still open: runtime upgrade, rule migration, AI provider outage. Persistence recovery, full replay, and a minimal chaos kill/reopen cycle are covered.

**M21 remains blocked.** Preconditions not met:

* profiling has not identified a real bottleneck (perf stage still waived);
* consistency boundaries / fencing / cross-partition workflows are undocumented and unimplemented;
* Stream ownership is trivially single-Stream (no multi-writer model);
* failover tests exist only as journal reopen, not partition writer failover.

Still out of scope: M20 at roadmap scale (1k Entities), M21 partitioning, full property/perf/chaos suites, AI outage drill, rule migration drill.

---

# Milestone 18 — Reality Invariant Registry

## Objective

Formalize all foundational invariants into executable governance.

## Required Deliverables

* machine-readable registry;
* invariant identifiers;
* test mapping;
* runtime assertion mapping;
* severity classification;
* documentation references;
* certification inclusion.

## Exit Criteria

Milestone 18 is complete when every foundational invariant has:

* an owner;
* a scope;
* an enforcement point;
* at least one automated verification strategy;
* certification status.

---

# Milestone 19 — World Certification Pipeline

## Objective

Create automated certification for runtime releases.

## Required Stages

```text id="rdm26"
Compile
    ↓
Static Verification
    ↓
Reducer Tests
    ↓
Property Tests
    ↓
Replay Corpus
    ↓
Migration Corpus
    ↓
Security Tests
    ↓
Performance Tests
    ↓
Chaos Tests
    ↓
World Certification
```

## Required Certification Artifacts

* runtime version;
* artifact hash;
* replay hashes;
* tested Event versions;
* tested rule versions;
* tested protocol versions;
* migration results;
* invariant results;
* performance profile;
* approved waivers.

## Exit Criteria

A release cannot host certified Worlds unless it passes the declared certification scope.

---

# Milestone 20 — The Living World Test

## Objective

Establish the enduring laboratory World defined in `018_TESTING.md`.

## Initial Living World

The first Living World SHOULD contain:

* 1,000 or more autonomous Entities;
* multiple settlements;
* two or more currencies or barter contexts;
* production chains;
* Markets;
* Contracts;
* teaching;
* reputation;
* institutions;
* environmental schedules;
* deterministic and AI-controlled Actors;
* periodic fault injection.

The exact scale must follow available infrastructure.

Continuity matters more than initial size.

## Required Operations

* continuous invariant scan;
* periodic full replay;
* Snapshot validation;
* migration rehearsal;
* model upgrade testing;
* economic health monitoring;
* memory and storage growth monitoring;
* fault injection.

## Exit Criteria

Milestone 20 is not permanently completed.

The Living World Test becomes a permanent engineering process.

Its initial establishment is complete when it survives:

* one runtime upgrade;
* one rule migration;
* one persistence recovery;
* one AI provider outage;
* one full replay;
* one chaos cycle.

---

# Milestone 21 — Partitioned World Execution

## Objective

Scale authoritative execution without creating multiple conflicting realities.

## Preconditions

Partitioning MUST NOT begin merely because distribution is architecturally interesting.

It begins only when:

* profiling identifies a real bottleneck;
* consistency boundaries are documented;
* Stream ownership is stable;
* failover tests exist;
* fencing is implemented;
* cross-partition workflows are modeled.

**Workspace status (2026-07):** blocked. M20 deepen supplies growth metrics (`entity_count`, `schedule_count`, `journal_bytes`, timings) and a journal kill/reopen chaos cycle, but does **not** constitute a measured bottleneck, fencing, or partition failover. Do not start M21 until those preconditions are satisfied with evidence.

## Possible Partition Boundaries

* World;
* region;
* Boundary group;
* institution;
* Aggregate;
* Stream family.

## Required Features

* partition ownership;
* authoritative writer;
* fencing;
* message routing;
* cross-partition Saga;
* partition migration;
* observability;
* replay.

## Exit Criteria

Milestone 21 is complete when:

* one partition can fail without creating conflicting history;
* stale writers cannot commit;
* cross-partition workflows preserve semantics;
* Entity and World identity survive repartitioning;
* simulation and chaos tests pass.

---

# Milestone 22 — Multi-World Runtime

## Objective

Host multiple independent Worlds within one Nexus deployment.

## Required Features

* strict World isolation;
* resource quotas;
* separate rule bundles;
* separate histories;
* separate observer scopes;
* separate schedules;
* import and export;
* World hibernation;
* World termination;
* certification profile.

## Required Invariant

```text id="rdm27"
No ordinary Action or Event may mutate two Worlds ambiguously.
```

## Exit Criteria

Milestone 22 is complete when:

* Worlds cannot access each other's private State;
* failure in one World does not corrupt another;
* World identity survives migration;
* quotas prevent one World from exhausting all resources;
* import does not collide with existing identity.

---

# Milestone 23 — Federation and Cross-World Interaction

## Objective

Support explicit interaction between independent Worlds or Nexus deployments.

## Preconditions

Federation is one of the last foundational capabilities.

It requires mature:

* identity;
* security;
* Event verification;
* protocol versioning;
* economic invariants;
* lineage;
* compensation;
* trust policy.

## Possible Features

* verified communication;
* Entity export;
* knowledge exchange;
* external market settlement;
* shared public history;
* cross-World portals.

## Exit Criteria

Milestone 23 is complete when:

* remote Events do not automatically become local truth;
* trust roots are explicit;
* replay attacks are prevented;
* duplicated exported Entities are prevented;
* failed transfer has explicit compensation;
* lineage remains inspectable.

---

# Milestone 24 — Rich Client Ecosystem

## Objective

Enable multiple sophisticated Clients without changing runtime authority.

## Possible Clients

* web Client;
* terminal Client;
* mobile Client;
* two-dimensional Client;
* three-dimensional Client;
* audio Client;
* accessibility Client;
* administrative Client;
* replay Client;
* AI Client.

## Required Principle

All Clients must observe the same World through different Lenses.

## Exit Criteria

Milestone 24 is complete when:

* at least three materially different Clients coexist;
* none contains authoritative domain logic;
* observer permissions are consistent;
* historical and live views remain distinct;
* accessibility representations expose equivalent semantics.

---

# Release Stages

Nexus releases SHOULD follow maturity stages.

---

# Stage 0 — Experimental

Characteristics:

* API instability;
* disposable Test Worlds;
* no persistence compatibility promise;
* rapid architectural validation.

Expected during Horizon I.

---

# Stage 1 — Development Runtime

Characteristics:

* persistent local Worlds;
* Event and Snapshot compatibility within minor versions;
* terminal Client;
* early protocol;
* no public stability guarantee.

Expected during Horizon II.

---

# Stage 2 — Alpha

Characteristics:

* Minimum Viable World;
* human participation;
* crafting;
* Skills;
* reputation;
* local economy;
* replay corpus;
* migration policy;
* limited external testing.

Expected after Horizon III.

---

# Stage 3 — Living Alpha

Characteristics:

* deterministic agents;
* institutional continuity;
* initial AI observer;
* autonomous World activity;
* operational monitoring;
* Living World Test initiated.

Expected during Horizon IV.

---

# Stage 4 — Beta

Characteristics:

* World Certification;
* tested migration paths;
* security review;
* backup restoration;
* stable protocol subset;
* multiple Clients;
* long-running public Worlds;
* defined support policy.

---

# Stage 5 — Stable Runtime

Characteristics:

* documented compatibility policy;
* certified release process;
* historical Event support;
* operational runbooks;
* disaster recovery;
* mature security controls;
* sustained Living World evidence.

Stable does not mean complete.

It means trusted to preserve declared Worlds.

---

# Versioning Strategy

Nexus versioning SHOULD distinguish:

* runtime version;
* Event schema version;
* Snapshot schema version;
* protocol version;
* Rule bundle version;
* Client projection version;
* AI policy version;
* World application version.

These versions MUST NOT be collapsed into one number.

---

# Compatibility Policy

Before Alpha, compatibility MAY be limited.

From Alpha onward, the project SHOULD define:

* supported Event versions;
* supported Snapshot versions;
* supported protocol versions;
* migration windows;
* deprecation process;
* World Certification scope.

---

# Documentation Governance

The current twenty documents define the foundational conceptual architecture.

Implementation changes MUST remain traceable to documentation.

---

# Architecture Decision Records

Significant implementation decisions SHOULD use Architecture Decision Records.

Examples include:

* Event Store choice;
* serialization format;
* protocol transport;
* identifier format;
* World Time representation;
* scheduling strategy;
* Snapshot encoding;
* AI provider abstraction;
* partition model.

An ADR explains implementation choice.

The foundational documents explain architectural meaning.

---

# Document Change Policy

A change affecting foundational semantics SHOULD update the relevant documentation before or with implementation.

Examples include:

* changing Event authority;
* changing identity meaning;
* adding a new EARST stage;
* redefining ownership;
* permitting AI inside Reducers;
* changing World Time semantics.

Such changes require architectural review.

---

# Invariant Change Policy

Reality Invariants MUST NOT be weakened merely because implementation finds them inconvenient.

An invariant change requires:

* explicit proposal;
* affected Worlds;
* migration consequences;
* documentation changes;
* test changes;
* certification impact;
* approval.

---

# Backlog Classification

Future work SHOULD be classified as:

* foundational;
* runtime capability;
* application feature;
* Client feature;
* infrastructure;
* operational;
* research;
* optimization.

This prevents application ideas from silently entering the runtime core.

---

# Technical Risk Register

The roadmap SHOULD maintain a living risk register.

Key initial risks include the following.

---

# Risk: Overengineering Before the First World

## Failure Mode

The project spends months designing generic abstractions without producing one living artifact.

## Mitigation

* prioritize Milestones 1 through 3;
* use one vertical slice;
* reject speculative generalization;
* demonstrate through CLI early.

---

# Risk: Event Model Becomes Generic CRUD History

## Failure Mode

Events become field-update records rather than domain facts.

## Mitigation

* Event Catalog;
* domain naming review;
* reducer tests;
* historical explanation tests.

---

# Risk: Event Sourcing Complexity

## Failure Mode

The project adopts full Event Sourcing patterns without understanding operational costs.

## Mitigation

* start with one World and simple Streams;
* retain materialized State;
* use Snapshots;
* measure replay;
* avoid unnecessary microservices.

---

# Risk: Universal Abstractions Hide Domain Meaning

## Failure Mode

Everything becomes a generic Entity, component, command, or Event with no strong domain semantics.

## Mitigation

* preserve typed domain Actions and Events;
* use generic infrastructure beneath domain-specific language;
* require explainable State transitions.

---

# Risk: AI Distracts From Runtime Foundation

## Failure Mode

The project focuses on dialogue before deterministic Reality exists.

## Mitigation

* no AI-controlled Entities before Milestone 13;
* AI begins as Observer;
* fallback remains deterministic.

---

# Risk: Economy Becomes an Exploit Multiplier

## Failure Mode

Duplication, stale concurrency, or uncontrolled issuance destroys persistent value.

## Mitigation

* property tests;
* strong economic invariants;
* idempotency;
* local Market scope;
* Living World simulation.

---

# Risk: Persistence Locks the Architecture Too Early

## Failure Mode

Database schema becomes the domain model.

## Mitigation

* persistence adapters;
* Event contracts;
* domain-owned types;
* reconstruction tests;
* export format.

---

# Risk: Distribution Creates Multiple Realities

## Failure Mode

Premature multi-node writes cause split-brain or semantic ambiguity.

## Mitigation

* begin as cohesive deployment;
* explicit single writer per scope;
* delay partitioning;
* implement fencing before failover.

---

# Risk: Documentation Diverges From Code

## Failure Mode

The conceptual architecture becomes ceremonial while implementation follows shortcuts.

## Mitigation

* ADRs;
* invariant tests;
* documentation references in code reviews;
* certification gates;
* periodic architecture review.

---

# Risk: The Project Never Produces a Playable World

## Failure Mode

The engine remains technically impressive but experientially empty.

## Mitigation

* Minimum Viable World target;
* terminal Client;
* one complete social-economic loop;
* external playtesting after Horizon III.

---

# Non-Goals of the Initial Roadmap

The initial roadmap explicitly does not prioritize:

* high-fidelity graphics;
* combat system;
* large procedural maps;
* thousands of item types;
* global Market;
* global chat;
* mobile application;
* blockchain integration;
* player housing customization;
* advanced animation;
* virtual reality;
* federation;
* massive concurrency;
* proprietary scripting language;
* plugin marketplace.

These may become valid later.

They are not required to prove Nexus.

---

# First Application: Living World

The first Nexus application SHOULD remain intentionally narrow.

A recommended initial setting is a small frontier settlement or isolated region.

---

# Initial World Fantasy

The first Living World may center on:

* a small settlement;
* surrounding forest;
* river or mine;
* limited resources;
* builders;
* gatherers;
* merchants;
* one institution;
* persistent construction;
* local reputation;
* material scarcity.

This setting supports:

* topology;
* crafting;
* Skills;
* economy;
* institutions;
* history;
* autonomous agents;

without requiring combat.

---

# Initial Core Loop

A possible initial core loop is:

```text id="rdm28"
Observe local need
    ↓
Gather or acquire resources
    ↓
Learn or apply Technique
    ↓
Contribute to a Process
    ↓
Produce persistent change
    ↓
Receive contextual reputation
    ↓
Exchange value
    ↓
Create new local possibilities
```

The loop generates history rather than disposable rewards.

---

# First Persistent Story

The first product demonstration SHOULD not focus on feature quantity.

It should demonstrate one causal story.

Example:

```text id="rdm29"
A Player cuts trees.

The forest resource changes.

Wood enters a Material Batch.

The Player learns basic construction.

A bridge construction Process begins.

Another Entity contributes metal.

The Player disconnects.

The Process continues.

A storm damages the unfinished bridge.

The Player returns.

The bridge requires repair.

The settlement remembers the contributors.

Trade routes change after completion.
```

This story would exercise nearly every foundational concept.

---

# Definition of Progress

Project progress MUST NOT be measured primarily by:

* lines of code;
* number of crates;
* number of database tables;
* number of Event Types;
* number of planned features.

Progress should be measured by proven capabilities.

Examples include:

* World survives restart;
* replay hash matches;
* Action retry is safe;
* schedule recovers;
* Entity retains history;
* Observer projection remains private;
* one Process survives absence;
* one institution survives member turnover;
* Living World passes a month of execution.

---

# Milestone Exit Discipline

A milestone is complete only when all exit criteria are satisfied.

Partially implemented architecture should not be hidden by beginning many future milestones.

Exceptions require explicit documentation.

---

# Demonstration Requirement

Every milestone SHOULD end with a reproducible demonstration.

Example format:

```text id="rdm30"
Initial World
Actions submitted
Events committed
Final State
Replay result
Invariant report
```

---

# Performance Strategy

Performance optimization proceeds in stages.

---

# Stage A — Correctness First

Focus on:

* deterministic behavior;
* stable identity;
* Event integrity;
* testability;
* clear boundaries.

---

# Stage B — Measurement

Collect:

* Event throughput;
* Action latency;
* replay time;
* Snapshot size;
* projection delay;
* schedule backlog;
* memory growth.

---

# Stage C — Local Optimization

Optimize:

* indexes;
* serialization;
* allocation;
* query shape;
* Snapshot policy;
* caching;
* batching.

---

# Stage D — Parallelism

Introduce concurrency within proven consistency boundaries.

---

# Stage E — Partitioning

Distribute only after local and parallel optimization are insufficient.

---

# Security Roadmap

Security matures with the runtime but begins immediately.

---

# Initial Security Baseline

Before remote Clients:

* input validation;
* explicit authorization context;
* no direct Event publication;
* dependency scanning;
* secret-free repository;
* structured audit identifiers.

---

# Pre-Alpha Security Baseline

Before external Players:

* authentication;
* Session revocation;
* control authorization;
* projection filtering;
* protocol rate limits;
* economic idempotency;
* backup encryption;
* administrative separation.

---

# Pre-Beta Security Baseline

Before long-running public Worlds:

* threat models;
* penetration testing;
* incident response;
* tested recovery;
* administrator MFA;
* dual control for destructive operations;
* supply-chain provenance;
* tamper-evident history where required.

---

# Testing Roadmap

Testing complexity grows with each horizon.

---

# Horizon I Testing

* unit tests;
* reducer tests;
* domain Action tests;
* deterministic replay;
* initial invariants.

---

# Horizon II Testing

* persistence contract tests;
* crash recovery;
* Snapshot equivalence;
* schedule recovery;
* protocol retries;
* projection tests.

---

# Horizon III Testing

* property-based crafting and economy;
* lifecycle state machines;
* authorization matrix;
* simulation of local settlement;
* multi-Client reconciliation.

---

# Horizon IV Testing

* agent simulation;
* AI containment;
* prompt injection;
* long-running autonomy;
* institutional continuity;
* provider outage.

---

# Horizon V Testing

* World Certification;
* chaos;
* partition failover;
* migration corpus;
* Living World;
* multi-year accelerated simulation;
* federation security.

---

# Operational Roadmap

Operational maturity must follow actual World value.

---

# Local Development

Initially support:

* one process;
* one local database;
* deterministic test clock;
* terminal Client;
* structured logs.

---

# Shared Development Environment

Add:

* remote database;
* protocol gateway;
* metrics;
* multiple Clients;
* persistent Test Worlds.

---

# Alpha Operations

Add:

* automated backups;
* restoration tests;
* environment separation;
* deployment automation;
* basic alerts;
* read-only recovery mode.

---

# Beta Operations

Add:

* canary World;
* shadow replay;
* certification pipeline;
* incident runbooks;
* secret rotation;
* recovery objectives;
* audit retention.

---

# Stable Operations

Add as required:

* replication;
* partition ownership;
* fencing;
* regional recovery;
* archive;
* cold World storage;
* capacity governance.

---

# Project Decision Gates

Several decisions should be intentionally delayed.

---

# Storage Decision Gate

A production Event Store technology should be finalized only after:

* Event volume is measured;
* query patterns are known;
* Snapshot strategy exists;
* transaction boundaries are proven.

---

# Networking Decision Gate

Binary protocol or specialized transport should be introduced only after:

* JSON or simple structured protocol reveals real limitations;
* public message semantics stabilize;
* compatibility tests exist.

---

# ECS Decision Gate

A generalized ECS implementation should be adopted only if:

* Entity composition needs justify it;
* relationship and lifecycle semantics remain clear;
* domain Event meaning is not weakened.

Nexus Entities do not require a traditional game-engine ECS by definition.

---

# Microservices Decision Gate

Services should be separated only when at least one applies:

* independent scaling need;
* independent security boundary;
* independent ownership;
* different availability requirement;
* demonstrated operational bottleneck.

Conceptual domains do not automatically require deployment services.

---

# AI Provider Decision Gate

A provider abstraction should exist before provider-specific product dependency.

The first AI milestone may use one provider.

The architecture must preserve replacement.

---

# Graphical Client Decision Gate

A graphical Client should begin only after the terminal Client demonstrates a meaningful World loop.

Graphics should reveal Reality.

They must not be needed to complete it.

---

# Team Scaling

The roadmap assumes implementation may begin with one primary developer.

Architecture and milestone scope must reflect this reality.

---

# Single-Developer Strategy

A single developer SHOULD prioritize:

* one language;
* one repository;
* one deployment;
* one database;
* one protocol;
* one Client;
* one application;
* automated tests.

Avoid maintaining multiple production stacks during the foundational phases.

---

# Contributor Strategy

New contributors should be introduced through bounded areas such as:

* protocol SDK;
* terminal Client;
* test infrastructure;
* projections;
* documentation;
* application content.

Changes to authoritative EARST boundaries require deeper architectural review.

---

# Ownership of Core Domains

The project SHOULD identify maintainers for:

* identity;
* Events;
* persistence;
* Time;
* protocol;
* security;
* testing;
* application domain.

One person may initially own several areas.

The boundaries should still be explicit.

---

# Research Tracks

Some topics may remain research tracks outside the critical path.

Possible tracks include:

* advanced AI societies;
* procedural cultures;
* formal verification;
* distributed simulation;
* federation;
* natural-language interfaces;
* three-dimensional Clients;
* semantic Event compression;
* long-term institutional evolution.

Research tracks MUST NOT block the Minimum Viable World.

---

# Success Criteria

Nexus succeeds technically when it can preserve a World that remains:

* coherent;
* replayable;
* secure;
* observable;
* autonomous;
* extensible;
* explainable;
* recoverable.

Nexus succeeds experientially when a participant can say:

> Something happened here because I acted, and the World remembered after I left.

---

# Failure Criteria

The roadmap should be reconsidered if:

* no vertical World slice exists after substantial implementation;
* documentation and code contradict each other;
* direct State mutation becomes common;
* Events become generic updates;
* AI becomes required for core simulation;
* replay is routinely broken;
* migrations discard history;
* application content cannot be built without runtime changes;
* the project spends more time on hypothetical scale than existing World behavior.

---

# Immediate Implementation Sequence

The recommended immediate sequence after documentation completion is:

```text id="rdm31"
1. Create the Rust workspace boundaries.

2. Define strongly typed identifiers.

3. Define World and Entity lifecycle types.

4. Define Action and Event envelopes.

5. Implement an in-memory Event Store contract.

6. Implement deterministic Reducers.

7. Implement CreateWorld.

8. Implement CreateEntity.

9. Implement MoveEntity.

10. Implement full replay.

11. Implement the first Reality Invariant tests.

12. Build a minimal terminal Client.

13. Add World Time.

14. Add one persistent scheduled consequence.

15. Replace in-memory persistence with a durable adapter.
```

No AI, economy, graphics, or distributed cluster is required before this sequence is complete.

---

# First Code Targets

The first domain types may include:

```text id="rdm32"
WorldId
EntityId
BoundaryId
ActionId
EventId
StreamId
ScheduleId
WorldTime
StreamRevision
```

The first interfaces may include:

```text id="rdm33"
ActionHandler
EventStore
StateRepository
SnapshotStore
ScheduleRepository
ProjectionBuilder
WorldClock
```

The first domain structures may include:

```text id="rdm34"
World
Entity
Boundary
Connection
ObserverContext
```

The first Events may include:

```text id="rdm35"
WorldCreated
EntityCreated
BoundaryCreated
ConnectionCreated
EntityMoved
WorldTimeAdvanced
ScheduleCreated
ScheduleEvaluated
```

The exact names may evolve through implementation.

Their completed-fact semantics must remain.

---

# First Reality Invariants

The initial implementation SHOULD begin with at least these invariants:

```text id="rdm36"
NEXUS-INV-ID-001
World identity is stable and unique.

NEXUS-INV-ID-002
Entity identity is never reused.

NEXUS-INV-EVENT-001
Committed Events are immutable.

NEXUS-INV-EVENT-002
Stream revisions are monotonic and unique.

NEXUS-INV-ACTION-001
Duplicate idempotent Actions produce at most one logical consequence.

NEXUS-INV-STATE-001
Authoritative State changes only through Events.

NEXUS-INV-REPLAY-001
Identical history and versions produce identical State.

NEXUS-INV-TIME-001
A schedule is reevaluated before producing a future fact.

NEXUS-INV-CLIENT-001
Clients cannot publish authoritative Events.

NEXUS-INV-WORLD-001
The World continues without connected Clients.
```

---

# First Demonstration

The first public or internal Nexus demonstration SHOULD be intentionally simple.

A possible demonstration:

```text id="rdm37"
The runtime starts.

A World is created.

A village and forest are created.

An Entity appears in the village.

A terminal Client connects.

The Player moves the Entity to the forest.

The Entity cuts a tree.

A regrowth evaluation is scheduled.

The Client disconnects.

The runtime restarts.

The World reconstructs from Events.

World Time advances.

The tree regrowth is evaluated.

The Client reconnects.

The forest has changed.

The full Event history is displayed.

Replay produces the same State.
```

This is not merely a technical demo.

It proves the foundational promise of Nexus:

> Reality persists beyond observation.

---

# Normative Requirements

The Nexus Roadmap:

* MUST prioritize vertical slices;
* MUST preserve the Twelve Laws from the first milestone;
* MUST establish Event history before complex systems;
* MUST establish deterministic replay before economy or AI;
* MUST establish durable persistence before long-running public Worlds;
* MUST establish Player and Entity separation before multi-Client participation;
* MUST establish deterministic autonomy before AI autonomy;
* MUST establish observer security before exposing private Worlds;
* MUST establish Reality Invariants before World Certification;
* MUST establish a Minimum Viable World before pursuing massive scale;
* MUST delay distribution until consistency boundaries are proven;
* MUST treat the Living World Test as a permanent engineering capability;
* MUST preserve implementation replaceability;
* MUST remain aligned with EARST.

Each milestone:

* MUST define a coherent objective;
* MUST produce an observable artifact;
* MUST define exit criteria;
* MUST add or verify Reality Invariants;
* MUST include tests;
* MUST preserve prior milestone behavior;
* MUST not be considered complete through type definitions alone.

The Minimum Viable World:

* MUST survive restart;
* MUST continue without connected Players;
* MUST support at least one persistent production chain;
* MUST support contextual progression;
* MUST support persistent consequence;
* MUST support observer projections;
* MUST support historical replay;
* MUST remain headless.

AI adoption:

* MUST occur after deterministic World autonomy;
* MUST begin with observation or low-risk agency;
* MUST use Action boundaries;
* MUST include fallback;
* MUST remain provider-independent conceptually.

Scaling:

* MUST follow measurements;
* MUST preserve identity;
* MUST preserve Event ordering where required;
* MUST prevent conflicting authoritative writers;
* MUST not change World semantics merely to increase throughput.

The roadmap SHOULD:

* use a modular monolith initially;
* use one primary language;
* use one initial durable database;
* use a terminal Client first;
* maintain a technical risk register;
* maintain Architecture Decision Records;
* maintain a Reality Invariant Registry;
* maintain a historical replay corpus;
* produce certification artifacts;
* preserve a permanent Living World;
* keep research tracks outside the critical path.

The roadmap MAY:

* change implementation technologies;
* change milestone internals;
* change application setting;
* introduce additional milestones;
* reorder non-dependent Client work;
* experiment with multiple AI providers;
* add application-specific systems after the Minimum Viable World.

It MUST NOT silently abandon the architectural guarantees established by the foundational documents.

---

# Anti-Patterns

## Build Every System at Once

Implementing AI, crafting, economy, networking, persistence, and graphics in parallel before one vertical slice works.

Why it fails:

Integration risk compounds before any Reality is proven.

---

## Framework-First Development

Spending months building abstractions before one World Action completes.

Why it fails:

The architecture is never tested against real domain behavior.

---

## Graphical Prototype as Runtime Foundation

Building the first World inside a graphical engine and later attempting to extract authority.

Why it fails:

Rendering and Reality become coupled.

---

## AI-First World

Using language models to generate all behavior before deterministic World Rules exist.

Why it fails:

The World depends on uncertain interpretation.

---

## Microservices Before Boundaries

Deploying every conceptual domain independently.

Why it fails:

Operational complexity appears before consistency semantics are understood.

---

## Database Schema as Roadmap

Measuring progress by completed tables.

Why it fails:

Persistence representation is confused with World capability.

---

## Event Catalog Explosion

Creating hundreds of speculative Event Types before domain Actions exist.

Why it fails:

Events become guesses rather than historical facts.

---

## Premature Massive Scale

Designing immediately for millions of concurrent Entities.

Why it fails:

Complexity prevents validating the first ten Entities.

---

## Temporary Direct Mutation

Allowing direct State mutation until Event infrastructure is ready.

Why it fails:

Temporary shortcuts become permanent domain paths.

---

## Testing Later

Implementing milestones without invariant and replay tests.

Why it fails:

Historical defects accumulate before detection.

---

## AI Without Fallback

Making persistent Entities depend entirely on one provider.

Why it fails:

Provider failure stops World autonomy.

---

## Graphics as Progress Metric

Counting models, maps, or animations as runtime completion.

Why it fails:

Representation volume does not prove Reality.

---

## Infinite Backlog Without Gates

Beginning future milestones while foundational exit criteria remain unmet.

Why it fails:

The project becomes broad and shallow.

---

## Optimize Without Measurement

Introducing distributed storage, binary protocols, or caches based on imagined bottlenecks.

Why it fails:

Complexity increases without proven need.

---

## Change Laws to Match Code

Weakening invariants because implementation violates them.

Why it fails:

Defects redefine architecture.

---

## Living World Replacement

Frequently resetting the continuous Test World.

Why it fails:

Long-history defects never appear.

---

## Roadmap as Deadline Fiction

Assigning arbitrary dates without considering evidence, risk, or team capacity.

Why it fails:

The roadmap becomes a performance rather than an engineering instrument.

---

# Architectural Consequences

## Nexus Begins Small Without Becoming Small

The first World is narrow, but every transition follows the final authority model.

---

## Every Milestone Strengthens Continuity

New systems build on proven identity, history, Time, and persistence.

---

## Complexity Arrives Only With Evidence

Distribution, AI, and rich Clients enter after their boundaries are established.

---

## Product and Runtime Evolve Together

The Living World validates Nexus while Nexus enables the Living World.

---

## Testing Becomes Development Infrastructure

Reality Invariants and replay guide every phase.

---

## History Gains Increasing Value

Older Worlds become certification corpora for future versions.

---

## The First Client Does Not Limit the Future

A terminal Client proves semantics without defining representation.

---

## The First World Becomes the First Laboratory

Its history can survive through every subsequent runtime generation.

---

# Design Checklist

Before adding or changing a roadmap milestone, answer:

1. Which architectural risk does this milestone reduce?

2. Which user-visible or operator-visible capability does it produce?

3. Which complete EARST path does it exercise?

4. Which Reality Invariants does it introduce or verify?

5. Can the result be demonstrated independently?

6. Can the result survive if development stops afterward?

7. Does it require previous milestones to be complete?

8. Is it runtime functionality or application functionality?

9. Is a Client concern entering the runtime?

10. Is an implementation choice being mistaken for architecture?

11. Does it preserve headless execution?

12. Does it preserve deterministic replay?

13. Does it preserve World continuity?

14. Does it introduce new persistent identity?

15. Does it introduce new migration responsibility?

16. Does it require stronger security?

17. Does it require a new consistency boundary?

18. Does it require distribution, or merely better local implementation?

19. Can it be tested through property or simulation?

20. Does the Living World Test need to exercise it?

21. Which certification gate applies?

22. What is explicitly excluded from the milestone?

23. What are the exit criteria?

24. Does it preserve the Twelve Laws of Nexus?

---

# Relationship with EARST

The roadmap is ordered around increasingly complete expressions of EARST as defined in `adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md`.

```text id="rdm38"
Horizon I
Proves Entity, Action, Resolution, State, and Time.

Horizon II
Proves that EARST survives infrastructure.

Horizon III
Proves that EARST produces society and economy.

Horizon IV
Proves that EARST supports autonomous life.

Horizon V
Proves that EARST survives scale, failure, and long history, including the mature Living World Test.
```

Every roadmap capability must eventually pass through:

```text id="rdm39"
Entity
    acts through

Action
    evaluated by

Resolution
    producing accepted Events when facts are established, then

State
    materialized through Reducers and evolving through

Time
```

The roadmap does not add another model to Nexus.

It defines the order in which the existing model becomes executable.

---

# Relationship with Other Documents

This document depends on the complete foundational documentation set:

* `000_PHILOSOPHY.md`
* `001_INDEX.md`
* `002_VISION.md`
* `003_PRINCIPLES.md`
* `004_NEXUS_ARCHITECTURE.md`
* `adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md`
* `005_WORLD_MODEL.md`
* `006_ENTITY_SYSTEM.md`
* `007_PLAYER_MODEL.md`
* `008_REPUTATION.md`
* `009_SKILLS.md`
* `010_CRAFTING.md`
* `011_ECONOMY.md`
* `012_EVENTS.md`
* `013_NETWORK_PROTOCOL.md`
* `014_PERSISTENCE.md`
* `015_AI.md`
* `016_CLIENTS.md`
* `017_SECURITY.md`
* `018_TESTING.md`

This document establishes the implementation path for:

* source-code architecture;
* Architecture Decision Records;
* Reality Invariant Registry;
* Event Catalog;
* protocol schemas;
* release process;
* World Certification;
* Living World application development;
* long-term Nexus governance.

---

# Public alpha work

The constitutional horizons above remain the long-term product path. Separately, the repository is preparing an honest **public open-source alpha** (`v0.1.0-alpha.1`) that packages what already exists, fixes blocking correctness and local-security gaps, and makes the project approachable to strangers.

- Baseline freeze: [`docs/releases/BASELINE_D984D9D.md`](releases/BASELINE_D984D9D.md) (`d984d9d69a82277c92e79384fd4752228d73a845`, 2026-07-16).
- Engineering execution plan for that release lives outside the constitutional docs (maintainer working copy). It does **not** rewrite Horizon sequencing or accept ADR-0002 by itself.
- Public alpha claims only capabilities proven at the tagged commit. Proposed topology (ADR-0002) and hosted public servers remain post-alpha tracks.

---

# Final Statement

The vision of Nexus is vast.

The implementation must begin with one fact.

One World.

One Entity.

One Action.

One Event.

One State transition.

One consequence that survives Time.

From there, the World may learn.

It may build.

It may trade.

It may remember.

It may govern.

It may create institutions.

It may host human and artificial minds.

It may continue after its creators leave.

But none of that begins by attempting to build everything.

It begins by creating the smallest Reality that is true.

Then preserving it.

Then allowing it to grow.

The roadmap does not promise that Nexus will become a living universe.

It defines the sequence through which Nexus may earn that right.

The summit is visible.

The route is long.

The first step is now.

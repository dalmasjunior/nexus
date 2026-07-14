# Nexus Event Model

> **"Intentions request change. Events define what became true."**

---

* Project: Nexus
* Document: 012_EVENTS
* Status: Draft
* Version: 1.1
* Last Updated: 2026-07-14

---

# Abstract

This document defines the conceptual Event Model of the Nexus Runtime.

Events are immutable records of facts accepted by the authoritative runtime.

They are the language through which World Reality changes.

An Action represents an intention.

Resolution determines the authoritative outcome of that intention, including authorization and domain validation.

An Event records what actually happened when Resolution accepts a World fact.

State materializes the consequences of accepted Events through deterministic Reducers.

Nexus does not permit authoritative World State to change through direct mutation outside this process.

The Event Model exists to support:

* deterministic state transitions;
* historical reconstruction;
* auditing;
* replay;
* persistence;
* causality;
* provenance;
* observer notification;
* artificial intelligence reasoning;
* distributed execution;
* testing;
* debugging;
* World memory.

Events are not log messages.

They are not network packets.

They are not commands.

They are not arbitrary serialized objects.

They are durable domain facts with explicit identity, context, time, causality, meaning, and version.

---

# Scope

This document defines:

* the meaning of an Event;
* the distinction between Action, Event, State, notification, and log;
* Event identity;
* Event type;
* Event payload;
* World context;
* actors and subjects;
* World Time and Wall Clock time;
* causality;
* correlation;
* ordering;
* concurrency;
* consistency boundaries;
* Event streams;
* rejection Events;
* scheduled consequences;
* Event application;
* Event versioning;
* schema evolution;
* replay;
* snapshots;
* subscriptions;
* delivery guarantees;
* integration Events;
* privacy;
* redaction;
* interaction with EARST.

This document does not define:

* one specific Event Store technology;
* database schemas;
* message broker selection;
* transport encoding;
* public network protocol details;
* deployment topology;
* exact partitioning strategy;
* client rendering;
* application-specific Event catalogs.

Those concerns belong to implementation decisions or later documents.

---

# Core Position

Nexus is governed by one foundational runtime rule:

> Nothing changes the World directly.

Every authoritative change follows the EARST model defined in `adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md`:

```text id="evt01"
Entity
    ↓
Action
    ↓
Resolution
    ├── authorization
    ├── domain validation
    └── accepted or rejected outcome
    ↓
Accepted Event batch (when a World fact is established)
    ↓
Reducer → State
    ↓
Authorized projections
```

Time orders and contextualizes the complete transition.

The Event is the boundary between possibility and accepted fact.

Before an accepted Event, change is requested.

After an accepted Event is reduced into State, Reality has changed.

Ordinary rejected Actions produce Action Results, not automatically domain Events.

---

# Definition of an Event

An Event is an immutable, authoritative statement that a meaningful fact occurred within a World.

Examples include:

```text id="evt02"
EntityMoved
TreeCut
MaterialTransferred
BridgeCompleted
ContractAccepted
DebtRepaid
StormStarted
KnowledgeAcquired
EntityTerminated
```

An Event MUST describe something that has already become true.

An Event MUST NOT represent a future intention or unvalidated request.

---

# Event Grammar

A well-formed Event should be readable as a completed fact.

Preferred:

```text id="evt03"
BridgeCompleted
OwnershipTransferred
MedicinePrepared
EntityMoved
```

Discouraged:

```text id="evt04"
CompleteBridge
TransferOwnership
PrepareMedicine
MoveEntity
```

Imperative forms describe Actions.

Past or completed forms describe Events.

---

# Events Are Domain Facts

Events SHOULD use domain language.

Preferred:

```text id="evt05"
BladeForged
TaxPolicyEnacted
MembershipGranted
ShipmentDelivered
```

Overly generic:

```text id="evt06"
EntityUpdated
RecordChanged
StateModified
```

Generic Events may be useful for infrastructure projections.

They SHOULD NOT replace meaningful domain facts.

A domain Event should allow a reader to understand what changed without reconstructing arbitrary field differences.

---

# Event Is Not Action

An Action expresses intended change.

An Event records accepted change.

Example:

```text id="evt07"
Action:
CutTree

Possible outcomes:
TreeCut
ActionRejected (Action Result; domain Event only if the attempt became a World fact)
ToolDamaged
WoodProduced
```

One Action may produce:

* an Action Result without a public domain Event;
* one Event;
* multiple Events;
* rejection information and optional audit records;
* scheduled consequences.

An Action MUST NOT be persisted as proof that its intended outcome occurred.

---

# Event Is Not State

State answers:

> What is currently true?

An Event answers:

> What happened?

Example:

```text id="evt08"
Event:
EntityMoved from Village to Forest.

State:
Entity is currently located in Forest.
```

State may lose historical sequence.

Events preserve it.

---

# Event Is Not Notification

A Notification tells an observer that something occurred.

An Event is the authoritative fact itself.

Notifications may be:

* delayed;
* filtered;
* localized;
* aggregated;
* translated;
* duplicated;
* omitted;
* observer-specific.

The Event remains authoritative regardless of notification delivery.

---

# Event Is Not Log Message

A Log Message supports operations, diagnostics, or observability.

A Domain Event changes or explains World Reality.

Example:

```text id="evt09"
Domain Event:
ShipmentDelivered
```

```text id="evt10"
Operational Log:
Delivery projection updated in 14 ms.
```

Logs may be deleted according to operational policy.

Authoritative Events follow World history and retention rules.

---

# Event Is Not Network Message

A Network Message is a transport envelope.

It may contain:

* an Action;
* an Event projection;
* an acknowledgement;
* an error;
* a subscription request;
* a heartbeat.

The same Event may be represented through different protocols.

Transport representation MUST NOT define Event semantics.

---

# Event Is Immutable

Once accepted into authoritative history, an Event MUST NOT be edited in place.

If a previous fact must be corrected, the runtime records a new Event.

Example:

```text id="evt11"
OwnershipTransferred
    followed by
OwnershipRecordCorrected
```

Immutability preserves:

* auditability;
* replay;
* causality;
* trust;
* debugging;
* deterministic reconstruction.

---

# Historical Correction

An Event may later be discovered to contain incorrect attribution or data.

The runtime MUST NOT silently rewrite it.

Possible correction mechanisms include:

```text id="evt12"
EventSuperseded
RecordCorrected
IdentityMisattributionResolved
AdministrativeCorrectionApplied
```

The original Event remains part of history under appropriate access rules.

Current projections may reflect the correction.

---

# Event Identity

Every authoritative Event MUST have stable identity.

Event identity MUST be:

* unique within its World or globally unique;
* stable across persistence and replay;
* independent of transport delivery;
* independent of storage position;
* independent of projection format;
* independent of observer.

Event identity allows:

* deduplication;
* correlation;
* audit;
* causal linking;
* replay;
* external references.

---

# Event Identifier

An Event identifier SHOULD be opaque.

Example:

```text id="evt13"
event_01J5AB92ZQ7M4N8X3K6V0T1RCD
```

It MUST NOT rely solely on:

* sequence index;
* database row identifier;
* timestamp;
* client request identifier;
* Actor name.

A sequence number may accompany identity.

It should not be the only stable identity unless the World consistency model guarantees uniqueness.

---

# Event Type

Event Type identifies the semantic category of the fact.

Examples:

```text id="evt14"
nexus.entity.created
livingworld.bridge.completed
economy.contract.accepted
crafting.material.transformed
```

Event naming SHOULD:

* use stable domain language;
* distinguish different meanings;
* avoid UI terminology;
* remain versionable;
* avoid encoding temporary implementation modules.

---

# Event Namespace

Applications SHOULD namespace domain Events to avoid collisions.

Possible structure:

```text id="evt15"
<domain>.<subject>.<fact>
```

Examples:

```text id="evt16"
entity.lifecycle.created
world.topology.connection_added
economy.ownership.transferred
skills.knowledge.acquired
crafting.process.completed
```

Exact naming is an implementation convention.

Semantic stability is the requirement.

---

# Event Version

Every Event schema MUST have a version when persisted beyond one deployment.

Versioning may be represented by:

* explicit schema version;
* versioned Event Type;
* metadata;
* registry reference.

Event version MUST allow consumers and replay systems to interpret the payload according to its historical meaning.

---

# Event Envelope

An Event Envelope contains metadata required to interpret, order, trace, persist, or distribute an Event.

Conceptually:

```text id="evt17"
Event Envelope
├── Event ID
├── Event Type
├── Event Version
├── World ID
├── World Time
├── Recorded At
├── Actor
├── Subjects
├── Causation ID
├── Correlation ID
├── Stream
├── Sequence
├── Expected Revision
├── Payload
├── Visibility
└── Rule Version
```

Not every Event requires every field.

Required metadata MUST be explicit.

---

# Event Payload

The Event Payload contains domain facts specific to the Event Type.

Example:

```text id="evt18"
Event Type:
economy.ownership.transferred

Payload:
- entity
- previous_owner
- new_owner
- transfer_reason
- agreement
```

Payloads SHOULD include facts required for deterministic application and historical explanation.

Payloads SHOULD NOT include arbitrary complete State dumps unless the Event semantics require them.

---

# Minimal Sufficient Fact

An Event SHOULD contain enough information to:

* understand what happened;
* apply the State transition;
* preserve attribution;
* replay deterministically;
* support relevant projections;
* explain causality.

It SHOULD avoid duplicating unrelated State.

---

# Actor

The Actor is the World Entity or system identity whose action produced the Event.

Examples include:

* individual Entity;
* organization;
* environmental system;
* institution;
* automated machine;
* administrative authority.

The Actor answers:

> Who or what acted within the World?

---

# Initiating Participant

The external Player, AI controller, Account, Session, or integration that initiated an Action may be recorded separately from the Actor.

Example:

```text id="evt19"
Initiating Player:
player_123

Acting Entity:
entity_456
```

The public World Event may expose the acting Entity only.

Security audit records may retain external attribution.

---

# Subject

A Subject is an Entity, relationship, boundary, process, or World concept directly affected by an Event.

An Event may have:

* one primary Subject;
* multiple Subjects;
* no ordinary Entity Subject, such as a global World Event.

Example:

```text id="evt20"
TradeCompleted

Subjects:
- Trade Agreement
- Buyer
- Seller
- Goods
- Payment
```

---

# World Context

Every authoritative Event MUST belong to one World context.

The Event MUST identify the World whose Reality changed.

Cross-World interactions MUST produce explicit Events in each relevant World or a defined cross-World coordination model.

One Event MUST NOT ambiguously mutate multiple Worlds.

---

# World Time

Every Event MUST have a position in World Time.

World Time determines domain ordering and temporal meaning.

It may influence:

* deadlines;
* growth;
* decay;
* travel;
* reputation;
* contracts;
* production;
* historical interpretation.

---

# Recorded At

Recorded At is infrastructure time indicating when the runtime persisted or accepted the Event.

World Time and Recorded At MUST remain distinct.

Example:

```text id="evt21"
World Time:
Year 742, Day 18, 10:00

Recorded At:
2026-07-14T16:42:11Z
```

A historical simulation may process Events long after their World Time.

---

# Effective Time

Some domains may distinguish when an Event was recorded from when its fact became effective.

Example:

A law is enacted now but becomes effective next month.

The enactment Event occurs now.

A scheduled future consequence later produces:

```text id="evt22"
LawBecameEffective
```

The runtime SHOULD prefer explicit future Events over silently assigning future effect to current State.

---

# Ordering

Events require ordering only where domain correctness requires it.

Possible ordering scopes include:

* World;
* Entity;
* Aggregate;
* Boundary;
* Process;
* Stream;
* partition.

Nexus MUST NOT require one global total order when smaller consistency scopes are sufficient.

---

# Partial Ordering

Many World Events are independent.

Example:

```text id="evt23"
A tree grows in the north.

A contract is accepted in the south.
```

Neither necessarily requires ordering relative to the other.

The Event Model SHOULD support partial ordering.

---

# Sequence

A Sequence is a monotonic position within an Event Stream or ordering scope.

Sequence supports:

* replay;
* optimistic concurrency;
* gap detection;
* projection synchronization;
* deterministic application.

A sequence MUST identify its scope.

`Sequence 42` is meaningless without a Stream or partition context.

---

# Event Stream

An Event Stream is an ordered sequence of Events sharing a consistency or domain context.

Possible streams include:

* World Stream;
* Entity Stream;
* Aggregate Stream;
* Boundary Stream;
* Contract Stream;
* Crafting Process Stream;
* Market Stream.

Streams are conceptual.

They do not require one physical topic or database table.

---

# Stream Identity

Every Stream MUST have stable identity.

Examples:

```text id="evt24"
world:world_1
entity:entity_42
contract:contract_8
crafting_process:process_9
```

A single Event MAY be projected into multiple read-oriented streams.

It MUST have one authoritative persistence identity.

---

# Stream Revision

A Stream Revision represents the number or position of accepted Events in a Stream.

It enables optimistic concurrency.

Example:

```text id="evt25"
Expected Revision:
17

Current Revision:
18

Result:
Action rejected as stale.
```

---

# Optimistic Concurrency

Actions MAY declare expected revisions for affected consistency boundaries.

The runtime MUST reject or reevaluate Actions when authoritative State changed after the Actor's projection.

Optimistic concurrency helps prevent:

* duplicate ownership transfer;
* double spending;
* duplicate completion;
* stale movement;
* conflicting membership changes.

---

# Causality

Causality describes which Action or Event caused another Event.

The Event Model SHOULD preserve causality when it supports:

* explanation;
* debugging;
* provenance;
* reputation;
* compensation;
* distributed workflows;
* narrative generation.

---

# Causation ID

Causation ID identifies the immediate cause of an Event.

It may reference:

* Action ID;
* prior Event ID;
* scheduled consequence ID;
* administrative procedure.

Example:

```text id="evt26"
BridgeCompleted

Causation:
ConstructionFinalized Action
```

---

# Correlation ID

Correlation ID groups related Actions and Events belonging to one broader operation, workflow, request, or story.

Example:

```text id="evt27"
Correlation:
trade_01

Events:
OfferAccepted
PaymentReserved
GoodsTransferred
PaymentTransferred
TradeCompleted
```

Correlation does not necessarily imply direct causation between every Event.

---

# Causal Chain

A Causal Chain links facts across systems.

Example:

```text id="evt28"
StormStarted
    ↓
BridgeDamaged
    ↓
TradeRouteBlocked
    ↓
ShipmentDelayed
    ↓
ContractBreached
    ↓
ReputationChanged
```

The Reputation change is derived.

Relevant causal facts should remain traceable.

---

# Correlation Versus Causation

Correlation answers:

> Which Events belong to the same broader operation?

Causation answers:

> Which prior fact or Action directly produced this Event?

They MUST remain distinguishable.

---

# Action Identity

Every submitted Action SHOULD have stable identity when:

* retries are possible;
* deduplication matters;
* Events must reference the Action;
* audit is required;
* long-running workflows exist.

Action identity does not make the Action a fact.

---

# Idempotency

The runtime MUST define how repeated delivery of the same Action is handled.

For idempotent processing, the same Action identity SHOULD NOT produce duplicate authoritative Events.

Example:

A retried payment Action MUST NOT create two payments.

---

# Duplicate Events

Authoritative Event persistence MUST prevent accidental duplicate acceptance.

Consumers MAY receive the same Event multiple times.

Consumers MUST use Event identity or stream position for deduplication when delivery is at least once.

---

# Event Acceptance

An Event becomes authoritative only after the runtime accepts it within the required consistency boundary.

Acceptance may require:

* authorization;
* domain validation;
* concurrency validation;
* persistence;
* invariant validation;
* sequence assignment.

The exact commit boundary is an implementation decision.

The conceptual requirement is that an Event cannot be treated as fact before authoritative acceptance.

---

# Event Commit

Event Commit is the point at which the runtime considers the Event durable and authoritative.

After Commit:

* State transition may be materialized;
* observers may be notified;
* projections may update;
* external integrations may consume the Event.

The system MUST define behavior if notification fails after Commit.

The Event remains true.

---

# Event Application

Event Application transforms prior State into new State.

Conceptually:

```text id="evt29"
New State = Apply(Current State, Event)
```

Event application MUST be deterministic when replay is required.

---

# Reducer

A Reducer is a pure or effectively deterministic state transition function.

A Reducer:

* receives prior State;
* receives one Event;
* produces new State.

A Reducer MUST NOT:

* call external services;
* access hidden current time;
* generate randomness;
* perform authorization;
* publish unrelated messages;
* mutate another World;
* depend on Client state.

---

# Side Effects

Side effects occur after authoritative Event Commit.

Examples include:

* sending notification;
* updating search index;
* generating analytics;
* invoking integration;
* updating cache;
* scheduling downstream work.

Side effects MUST NOT determine whether the original Event is true.

---

# Projection

A Projection is a read-oriented State derived from Events.

Examples include:

* current Entity State;
* regional Market summary;
* Player perception;
* reputation view;
* World map;
* event timeline;
* administrative dashboard.

Projections are rebuildable.

---

# Projection Checkpoint

A Projection SHOULD track the latest processed Event position.

This supports:

* restart;
* gap recovery;
* replay;
* consistency monitoring;
* lag measurement.

---

# Projection Lag

Projections may update after authoritative Event Commit.

The runtime MUST distinguish:

* authoritative write consistency;
* projection freshness.

A stale projection MUST NOT become authoritative.

---

# Projection Failure

If a projection fails to update:

* the Event remains committed;
* the World fact remains true;
* the projection must recover;
* Clients may temporarily observe stale State.

The runtime SHOULD expose projection health.

---

# Event History

Event History is the ordered collection of authoritative facts retained for a World or Stream.

History enables:

* reconstruction;
* causality;
* provenance;
* explanation;
* institutional memory;
* audit;
* simulation;
* branching;
* analysis.

---

# Event Sourcing

Nexus conceptually uses Events as the language of State change.

An implementation MAY use full Event Sourcing as its persistence strategy.

The conceptual model does not require every projection to rebuild from the beginning on every load.

Snapshots and materialized State are permitted.

The following distinction remains mandatory:

* Events describe change;
* State describes current truth.

---

# Snapshot

A Snapshot is a materialized State representation at a known Event position.

Snapshots exist to accelerate:

* loading;
* replay;
* recovery;
* projection construction.

Snapshots are not Events.

They MUST NOT replace historical facts.

---

# Snapshot Metadata

A Snapshot SHOULD identify:

* World or Stream;
* revision;
* last included Event;
* schema version;
* rule version;
* creation time;
* integrity data.

---

# Replay

Replay applies historical Events to reconstruct State or projections.

Replay may support:

* debugging;
* tests;
* recovery;
* historical views;
* simulation;
* migration;
* causal analysis.

Replay MUST NOT re-execute external side effects as if they were new.

---

# Historical Replay

Historical Replay reconstructs Reality at a prior Event position or World Time.

This enables:

* historical inspection;
* dispute resolution;
* narrative generation;
* causal analysis;
* auditing.

Historical projections MUST use historically valid rule and schema interpretations where required.

---

# Live Replay

Live Replay rebuilds current State from history.

It MUST produce the same State when deterministic requirements hold.

---

# Branching Simulation

Applications MAY create hypothetical branches from historical State.

A branch may evaluate:

* alternate Actions;
* policy changes;
* economic outcomes;
* AI decisions;
* tests.

A simulation branch MUST NOT become authoritative World history without explicit merge or promotion rules.

---

# Event Versioning

Event schemas evolve.

Versioning MUST preserve historical meaning.

A consumer MUST know how to interpret every retained Event version it processes.

---

# Upcasting

Upcasting transforms an older Event representation into a newer in-memory representation without changing historical persisted data.

Upcasting MAY be used when:

* semantics remain equivalent;
* new fields can be derived;
* replay needs a unified model.

Upcasting MUST NOT fabricate facts absent from historical evidence.

---

# Event Migration

Persisted Event Migration changes historical stored representation.

It is high risk.

Migration MUST preserve:

* identity;
* order;
* meaning;
* causality;
* integrity;
* audit history.

Silent mass rewriting SHOULD be avoided.

---

# Semantic Versioning of Events

A field rename may be a representational change.

A change in domain meaning requires a new Event version or Event Type.

Example:

Changing `owner` from possession holder to legal owner is semantic.

It MUST NOT be treated as a harmless schema rename.

---

# Rule Version

An Event SHOULD record or imply the rule version under which it was accepted when this affects deterministic reconstruction.

Historical replay MUST NOT apply new rules retroactively unless explicitly performing migration or reinterpretation.

---

# Event Registry

A Nexus implementation SHOULD maintain an Event Registry defining:

* Event Type;
* schema version;
* owning domain;
* payload schema;
* invariants;
* visibility;
* retention;
* upcasters;
* consumers;
* deprecation status.

The Registry is a governance mechanism.

It MUST NOT become the runtime's only source of domain logic.

---

# Rejected Action

A rejected Action is not equivalent to a successful domain Event.

Rejection may produce:

* transport response;
* security audit record;
* private Actor feedback;
* public World Event, when the failed attempt itself has World consequences.

---

# Rejection Event

A Rejection Event MAY be authoritative when the attempt became observable or consequential.

Examples:

```text id="evt30"
UnauthorizedEntryAttemptDetected
ToolUseFailed
SpellcastingAttemptObserved
ContractOfferRejected
```

A malformed packet SHOULD NOT become a World Event.

---

# Rejection Reason

Rejection reasons SHOULD be explicit.

Examples include:

* not authorized;
* stale revision;
* missing resource;
* invalid location;
* prohibited rule;
* target unavailable;
* insufficient capability;
* expired Offer;
* invariant conflict.

External projections MAY hide sensitive details.

---

# Scheduled Consequence

A Scheduled Consequence represents a potential future evaluation.

It is not yet a completed fact.

Examples include:

* crop expected to mature;
* Contract expected to expire;
* storm expected to arrive;
* machine cycle expected to finish;
* debt expected to become due.

---

# Schedule Record

A Schedule Record SHOULD identify:

* schedule identity;
* World;
* due World Time;
* target;
* intended evaluation;
* causation;
* cancellation conditions;
* rule version.

---

# Due Evaluation

When scheduled time arrives, the runtime reevaluates current Reality.

It MUST NOT blindly convert the schedule into the expected Event.

Example:

```text id="evt31"
Scheduled:
BuildingCompletionEvaluation

Current Reality:
Building was destroyed.

Result:
BuildingCompleted is not emitted.
```

---

# Time-Driven Event

A Time-Driven Event is produced because World Time caused conditions to be evaluated.

Examples include:

```text id="evt32"
CropMatured
ContractExpired
StormArrived
DebtBecameDue
StructureDecayed
```

Time-driven Events follow the same acceptance and State transition rules as Actor-driven Events.

---

# Event Subscription

Observers and systems may subscribe to Event projections.

Subscriptions may filter by:

* World;
* Event Type;
* Entity;
* Boundary;
* Stream;
* visibility;
* observer permissions;
* correlation;
* time range.

Subscriptions MUST NOT expose unauthorized Events or payload fields.

---

# Subscription Cursor

A durable subscriber SHOULD maintain a cursor or checkpoint.

This supports:

* reconnect;
* replay;
* recovery;
* exactly-once effects at the consumer boundary;
* lag monitoring.

---

# Delivery Semantics

Event delivery may be:

* at most once;
* at least once;
* effectively once through deduplication;
* replayable;
* best effort for transient notifications.

Authoritative persistence and consumer delivery MUST remain distinct.

---

# At-Least-Once Delivery

At-least-once delivery is acceptable when consumers deduplicate by Event identity or Stream position.

Consumers MUST assume duplicate delivery unless stronger guarantees are explicitly provided.

---

# Exactly-Once Claims

Infrastructure-level exactly-once delivery is difficult and often misleading.

Nexus SHOULD prefer:

* durable Event identity;
* idempotent consumers;
* transactional outbox patterns;
* explicit checkpoints;
* deduplication.

---

# Event Bus

An Event Bus distributes Event projections to interested consumers.

The Event Bus is not automatically the source of truth.

The authoritative Event Store or commit mechanism defines historical truth.

A message broker may transport Events.

It does not define their domain semantics.

---

# Internal Domain Event

An Internal Domain Event is used within the authoritative runtime boundary.

It may contain sensitive or implementation-relevant domain data.

It is not automatically safe for external consumers.

---

# Integration Event

An Integration Event is a stable external representation published for another bounded system.

It may be derived from one or more internal domain Events.

Integration Events SHOULD:

* expose stable contracts;
* minimize internal coupling;
* hide private State;
* preserve necessary semantics;
* be independently versioned.

---

# Public World Event

A Public World Event is an observer-accessible historical fact.

Examples include:

* bridge completed;
* law enacted;
* Market founded;
* public election concluded.

Public visibility is a World Rule.

Not every authoritative Event is public.

---

# Private Event

A Private Event is visible only to authorized observers.

Examples include:

* private contract;
* hidden knowledge acquisition;
* confidential testimony;
* security-sensitive control transfer.

Privacy affects projection.

It does not make the Event less authoritative.

---

# Secret State Change

Some State changes may be unknown to ordinary observers.

The Event still exists in authoritative history.

Clients MUST NOT receive it unless permitted.

---

# Visibility

Event visibility MAY depend on:

* Actor;
* Subjects;
* location;
* membership;
* ownership;
* knowledge;
* institution;
* secrecy;
* legal authority;
* administrative role.

Visibility MUST be enforced server-side.

---

# Field-Level Visibility

Different observers may receive different projections of the same Event.

Example:

```text id="evt33"
Authoritative Event:
ShipmentDispatched
- sender
- recipient
- cargo
- route
- value
- security plan
```

Public projection may expose:

* shipment departed.

Recipient projection may expose:

* expected delivery and cargo.

Security projection may expose all fields.

---

# Event Redaction

Privacy, legal requirements, or security incidents may require Event data redaction.

Redaction MUST preserve historical integrity where possible.

Strategies may include:

* encryption key destruction;
* field replacement;
* pseudonymization;
* restricted access;
* tombstone metadata;
* external private payload separation.

Redaction MUST be auditable.

---

# Personal Data

Events SHOULD avoid storing unnecessary personal or platform data.

World identity SHOULD be used instead of hidden Account identity when sufficient.

Sensitive platform attribution may belong in separate security audit storage.

---

# Event Retention

Retention depends on Event purpose.

Possible categories include:

* permanent World history;
* long-term audit;
* temporary operational Event;
* private security Event;
* reconstructable projection Event;
* legally restricted data.

Retention policy MUST be explicit.

---

# Compaction

Event compaction removes or combines historical data.

Compaction is dangerous when it destroys:

* causality;
* provenance;
* reputation evidence;
* historical explanation;
* replay.

Compaction MAY be used for Events whose full history is not required, provided the World model and retention policy permit it.

---

# Archival

Old Events may move to archival storage.

Archival MUST preserve:

* identity;
* order;
* schema;
* integrity;
* retrieval capability;
* World association.

---

# Integrity

Authoritative Event history SHOULD support integrity verification.

Possible mechanisms include:

* checksums;
* hash chains;
* signatures;
* immutable storage;
* append-only controls;
* audit records.

The required mechanism depends on threat model and implementation.

---

# Tamper Evidence

High-value Worlds MAY require tamper-evident Event history.

Tamper evidence does not prevent every attack.

It helps detect unauthorized historical modification.

---

# Event Security

The runtime MUST protect against:

* forged Events;
* unauthorized Event publication;
* sequence manipulation;
* replay attacks;
* duplicate financial or inventory Events;
* payload tampering;
* identity spoofing;
* private Event leakage;
* schema confusion.

Detailed controls belong to `017_SECURITY.md`.

---

# Administrative Event

Administrative changes affecting World Reality MUST produce explicit Events.

Examples include:

```text id="evt34"
WorldSuspended
EntityRestored
OwnershipCorrected
RuleVersionActivated
AdministrativeAssetCreated
```

Administrative Events MUST preserve authority and reason.

---

# Recovery Event

Recovery procedures may produce Events such as:

```text id="evt35"
ProjectionRebuilt
WorldRestoredFromSnapshot
EventStreamReconciled
EntityRecovered
```

Operational recovery Events should remain distinguishable from domain facts.

---

# Event Failure

An Event cannot partially become authoritative.

Either it is committed within the required consistency boundary or it is not.

Downstream side effects may fail independently.

---

# Multi-Event Transaction

One Action may require multiple Events to commit atomically.

Example:

```text id="evt36"
PaymentTransferred
GoodsOwnershipTransferred
TradeCompleted
```

The consistency boundary MUST define whether these Events commit together.

---

# Event Batch

An Event Batch is a set of Events accepted as one atomic transition.

A Batch SHOULD identify:

* Batch ID;
* contained Events;
* order;
* causation;
* correlation;
* commit position.

Consumers must understand whether partial observation is possible.

---

# Saga

A Saga coordinates a long-running process across multiple consistency boundaries.

Examples include:

* shipment and payment;
* cross-region construction;
* institutional approval;
* complex Contract settlement.

A Saga does not provide one atomic transaction across the entire workflow.

It uses Events, state, and compensating Actions.

---

# Compensation

A Compensating Action attempts to address consequences of a previously committed Event.

It does not erase history.

Example:

```text id="evt37"
PaymentTransferred
    followed by
RefundTransferred
```

The payment still occurred.

The refund is a new fact.

---

# Rollback

Rollback of authoritative history SHOULD be avoided.

In most domain cases, compensation is preferred.

Administrative restoration may create a new World branch or explicit recovery Event.

---

# External Input

External systems may provide information used during validation.

Examples include:

* weather feed;
* payment provider;
* external identity service;
* AI result;
* legal data.

Relevant external outcomes MUST be captured as Events or Event payload facts if replay requires them.

---

# Non-Deterministic Input

Randomness, external service responses, and Wall Clock inputs MUST become explicit before State application.

Example:

```text id="evt38"
WeatherVariationSelected
value: 0.73
```

The Reducer consumes the recorded value.

It does not generate a new one.

---

# Event and AI

Artificial intelligence may:

* observe Event projections;
* infer context;
* choose Actions;
* generate summaries;
* classify information.

AI MUST NOT directly create authoritative domain Events without runtime validation.

AI output is an input or proposed Action until accepted.

---

# Event and Reputation

Events provide evidence for reputation.

Reputation is derived interpretation.

The Event:

```text id="evt39"
ContractBreached
```

is fact.

The conclusion:

```text id="evt40"
Entity is unreliable.
```

is observer-dependent reputation.

---

# Event and Knowledge

Knowledge acquisition or belief changes may produce Events.

The World fact and observer Knowledge remain distinct.

Example:

```text id="evt41"
HiddenRouteDiscovered
```

The route existed previously.

The discovering Entity's Knowledge changed.

---

# Event and Crafting

Crafting Events record actual transformations.

Preferred:

```text id="evt42"
MetalHeated
BladeShaped
BladeForged
```

A generic progress counter is insufficient as the only history.

---

# Event and Economy

Economic Events record transfer, agreement, payment, debt, and settlement.

Prices emerge from Offers and completed exchanges.

The Event Model does not assign Value.

---

# Event Catalog

Each Nexus application SHOULD maintain a documented Event Catalog.

For every Event Type, the catalog SHOULD define:

* meaning;
* owning domain;
* triggering Actions;
* validation conditions;
* payload;
* Subjects;
* Actor;
* visibility;
* stream;
* invariants;
* State transition;
* version;
* retention;
* consumers;
* security classification.

---

# Example: Entity Movement

Action:

```text id="evt43"
MoveEntity
actor: entity_42
destination: forest
```

Validation:

* Actor controls Entity;
* connection exists;
* destination permits entry;
* capacity is available;
* Entity is not immobilized.

Event:

```text id="evt44"
EntityMoved
entity: entity_42
from: village
to: forest
connection: road_7
```

State:

```text id="evt45"
entity_42 located_in forest
```

Observers receive permitted projections.

---

# Example: Contract Acceptance

Action:

```text id="evt46"
AcceptContract
actor: entity_b
contract: contract_9
```

Events:

```text id="evt47"
ContractAccepted
ObligationCreated
EscrowActivated
```

The Event Batch may commit atomically.

Later fulfillment produces new Events.

---

# Example: Scheduled Crop Growth

Scheduled consequence:

```text id="evt48"
EvaluateCropGrowth
due_at: world_day_18
```

At due time, the runtime evaluates:

* water;
* temperature;
* disease;
* crop state.

Possible Event:

```text id="evt49"
CropMatured
```

Alternative:

```text id="evt50"
CropGrowthDelayed
```

The schedule did not guarantee maturity.

---

# Example: Correcting Misattribution

Original Event:

```text id="evt51"
BridgeCompleted
creator: entity_42
```

New evidence proves multiple contributors.

Correction Event:

```text id="evt52"
BridgeAuthorshipCorrected
contributors:
- entity_42
- entity_91
- entity_103
```

Current provenance projection updates.

The original Event remains historically inspectable.

---

# Example: Duplicate Payment Request

Action:

```text id="evt53"
PayDebt
action_id: action_777
```

The runtime commits:

```text id="evt54"
DebtPaymentTransferred
DebtPartiallyRepaid
```

The Client retries `action_777`.

The runtime returns the prior result.

It MUST NOT create a second payment.

---

# Example: Projection Failure

Event committed:

```text id="evt55"
MarketOrderPlaced
```

The Market dashboard projection fails.

The Order still exists.

After recovery, the projection replays from its checkpoint.

---

# Normative Requirements

An authoritative Event:

* MUST represent a completed fact;
* MUST be immutable after commit;
* MUST have stable identity;
* MUST identify its World;
* MUST have an Event Type;
* MUST have a schema version;
* MUST have a World Time position;
* MUST preserve required Actor and Subject attribution;
* MUST preserve causation or correlation when required;
* MUST contain sufficient facts for deterministic State application;
* MUST NOT contain imperative intent as if it were completed fact;
* MUST NOT depend on Client interpretation;
* MUST NOT be silently edited;
* MUST NOT be treated as a log message or transport packet.

The Event Model:

* MUST distinguish Actions from Events;
* MUST distinguish Events from State;
* MUST distinguish Events from notifications;
* MUST support Event ordering within required scopes;
* MUST support optimistic concurrency;
* MUST support idempotent Action handling;
* MUST support replay;
* MUST support Event schema evolution;
* MUST support privacy-aware projections;
* MUST support scheduled consequences;
* MUST support zero-player time-driven Events;
* MUST support failure recovery;
* MUST integrate with EARST;
* MUST remain independent of storage technology.

Event application:

* MUST be deterministic where replay is required;
* MUST NOT perform external side effects;
* MUST NOT generate hidden randomness;
* MUST NOT query Client state;
* MUST NOT bypass invariants;
* MUST NOT mutate unrelated Worlds.

Event persistence:

* MUST preserve identity;
* MUST preserve required order;
* MUST preserve schema interpretation;
* MUST preserve World context;
* MUST prevent unauthorized publication;
* MUST expose commit success or failure clearly.

The Event Model SHOULD:

* preserve causality;
* preserve correlation;
* use domain-specific Event names;
* maintain an Event Registry;
* maintain an Event Catalog;
* support snapshots;
* support projection checkpoints;
* support branching simulation;
* support tamper evidence;
* support field-level visibility;
* support integration Event derivation;
* support correction Events;
* support archival.

The Event Model MAY:

* use full Event Sourcing;
* use aggregate streams;
* use a global World Stream;
* use partitioned Event storage;
* publish Events through a broker;
* support signed Events;
* support cross-World coordination;
* support selective compaction where history permits.

---

# Anti-Patterns

## Direct State Mutation

```text id="evt56"
entity.location = forest
```

Why it fails:

* history disappears;
* replay fails;
* observers cannot understand causality;
* invariants may be bypassed.

---

## Command as Event

```text id="evt57"
MoveEntityRequested
```

used as proof that movement occurred.

Why it fails:

An intention is not a fact.

---

## Generic Update Event

```text id="evt58"
EntityUpdated
```

as the primary domain history.

Why it fails:

Meaning, causality, and explanation disappear.

---

## Mutable Event

Editing a prior Event payload after discovery of new information.

Why it fails:

Historical integrity and auditability are destroyed.

---

## Event Without World

Persisting Events without explicit World context.

Why it fails:

Identity, time, order, and meaning become ambiguous.

---

## Event Without Version

Persisting long-lived Event payloads without schema version.

Why it fails:

Future replay cannot reliably interpret history.

---

## Hidden Randomness in Reducer

Generating random quality or damage while applying an Event.

Why it fails:

Replay produces different State.

---

## Side Effects During Replay

Sending notifications or charging external systems while rebuilding State.

Why it fails:

Historical reconstruction causes new real-world consequences.

---

## Broker as Source of Truth

Assuming message broker retention alone defines authoritative Event history without explicit durability guarantees.

Why it fails:

Transport and domain truth become confused.

---

## Global Total Order by Default

Forcing every World Event through one global sequence without domain need.

Why it fails:

Scalability and locality suffer.

---

## No Ordering Scope

Using sequence numbers without defining their Stream or consistency context.

Why it fails:

Concurrency behavior becomes ambiguous.

---

## Silent Event Migration

Rewriting old Events in place during deployment.

Why it fails:

History changes without audit.

---

## Event Equals Public Data

Sending every authoritative Event to every Client.

Why it fails:

Privacy, secrecy, perception, and security boundaries collapse.

---

## Notification as Persistence

Assuming that because Clients received a message, the Event is durable.

Why it fails:

Delivery does not prove authoritative commit.

---

## State Snapshot as History

Discarding all Events and retaining only current State.

Why it fails:

Causality, provenance, reputation evidence, and replay disappear.

---

## Schedule Equals Fact

Creating `BuildingCompleted` at scheduling time with a future timestamp.

Why it fails:

Current Reality may change before completion.

---

## Exactly-Once Illusion

Assuming infrastructure guarantees remove the need for idempotency.

Why it fails:

Retries and duplicate effects remain possible at system boundaries.

---

# Architectural Consequences

## Every Change Is Explainable

Current State can be traced to accepted facts.

---

## History Becomes Computable

Reputation, provenance, economy, and narrative can derive from Event history.

---

## Replay Becomes Possible

World State and projections can be reconstructed.

---

## Time Becomes Explicit

Scheduled and Actor-driven changes share one factual model.

---

## Clients Remain Observers

Clients receive Event projections but never define truth.

---

## Distribution Remains Feasible

Ordering and consistency can be scoped to relevant Streams and aggregates.

---

## Corrections Preserve History

New facts supersede or reinterpret prior records without silent mutation.

---

## AI Becomes Grounded

Artificial agents reason from accepted World facts and permitted projections.

---

## Testing Becomes Deterministic

Actions, Events, and State transitions can be verified independently.

---

## Persistence Becomes Domain-Oriented

Stored history reflects what happened rather than arbitrary object mutations.

---

# Design Checklist

Before introducing a new Event, answer:

1. Does the name describe a completed fact?

2. Which Action or prior Event caused it?

3. Which World owns it?

4. Who or what is the Actor?

5. Which Subjects are affected?

6. Which State transition does it produce?

7. Which invariants must already hold?

8. Which Event Stream or ordering scope applies?

9. Does it require atomic commit with other Events?

10. Which World Time and infrastructure time fields are required?

11. Which causal and correlation references are required?

12. What must be present for deterministic replay?

13. Is randomness explicit?

14. Which rule version interpreted the Action?

15. Which schema version defines the Event?

16. Who may observe the Event?

17. Do different observers require different projections?

18. Which retention policy applies?

19. Can the Event contain sensitive data?

20. How will correction be represented?

21. How will duplicate Action delivery be handled?

22. Which projections and integrations consume it?

23. Can its meaning be understood without inspecting arbitrary field differences?

24. Does it preserve the Twelve Laws of Nexus?

---

# Relationship with EARST

Event is not a separate letter in EARST.

Events are the durable facts produced by accepted Resolution and consumed by Reducers to materialize State.

```text id="evt59"
Entity
    identifies the participants

Action
    requests a change

Resolution
    authorizes, validates, and decides acceptance or rejection

Event
    records an accepted World fact

State
    materializes consequence through a Reducer

Time
    orders and contextualizes the fact
```

The Event is the irreversible conceptual boundary between intention and accepted Reality.

An Action may fail.

An accepted Event has happened.

---

# Relationship with Other Documents

This document depends on:

* `000_PHILOSOPHY.md`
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

This document establishes the foundation for:

* `013_NETWORK_PROTOCOL.md`
* `014_PERSISTENCE.md`
* `015_AI.md`
* `016_CLIENTS.md`
* `017_SECURITY.md`
* `018_TESTING.md`
* `019_ROADMAP.md`

---

# Final Statement

An Action is a request.

A projection is an interpretation.

A notification is an observation.

A log is an operational record.

An Event is a fact.

Once accepted, that fact becomes part of World history.

State may change again.

Observers may disagree.

Rules may evolve.

Clients may disappear.

The Event remains.

Nexus remembers because Reality changes through facts.

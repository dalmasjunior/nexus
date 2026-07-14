# Nexus Persistence Model

> **"The database stores records. Persistence preserves reality."**

---

* Project: Nexus
* Document: 014_PERSISTENCE
* Status: Draft
* Version: 1.1
* Last Updated: 2026-07-14

---

# Abstract

This document defines the conceptual Persistence Model of the Nexus Runtime.

Persistence is the mechanism through which World Reality survives:

* process termination;
* deployment;
* infrastructure failure;
* network interruption;
* storage migration;
* projection loss;
* long periods without observers.

Nexus does not define persistence as saving a game.

A World is not a temporary Session waiting to be serialized.

The World is authoritative reality.

Persistence ensures that this reality remains recoverable, explainable, ordered, and continuous across infrastructure boundaries.

The Persistence Model preserves:

* Events;
* World identity;
* Entity identity;
* State;
* World Time;
* causal relationships;
* Stream revisions;
* scheduled consequences;
* provenance;
* rule versions;
* schema versions;
* snapshots;
* projection checkpoints;
* integrity metadata.

Events preserve what happened.

Snapshots accelerate reconstruction.

Materialized State provides efficient access.

Projections provide observer-oriented views.

None of these concepts are interchangeable.

The Persistence Model exists to ensure that infrastructure may stop while the World continues to possess coherent historical identity.

---

# Scope

This document defines:

* persistence boundaries;
* authoritative history;
* Event storage;
* State materialization;
* snapshots;
* reconstruction;
* recovery;
* Stream persistence;
* World identity;
* Entity identity;
* revisions;
* scheduled consequences;
* transactions;
* durability;
* consistency;
* availability;
* archival;
* retention;
* compaction;
* migration;
* schema evolution;
* rule evolution;
* backup;
* restoration;
* integrity;
* corruption handling;
* privacy;
* deletion;
* branching;
* projection persistence;
* interaction with EARST.

This document does not define:

* one mandatory database;
* one mandatory Event Store;
* specific SQL schemas;
* storage provider;
* cloud platform;
* exact replication technology;
* backup software;
* deployment topology;
* network protocol details;
* final cryptographic algorithms;
* application-specific retention periods.

Those decisions belong to implementation, operations, security policy, or Architecture Decision Records.

---

# Core Position

Nexus rejects the following model:

```text id="per01"
World exists in memory.

Server periodically saves a file.

Server restarts.

File is loaded.
```

This model treats persistence as a secondary feature.

Nexus instead assumes:

```text id="per02"
World History
    is authoritative

Current State
    is materialized

Snapshots
    accelerate reconstruction

Infrastructure
    hosts the World temporarily
```

Persistence is not an export operation.

It is part of the World’s continuity.

---

# Definition of Persistence

Persistence is the preservation of sufficient authoritative information to reconstruct, explain, and continue a World across runtime and infrastructure lifecycles.

A persistent World SHOULD be able to answer:

* Which World is this?
* Which Entities exist?
* What is currently true?
* What happened previously?
* Which Events produced current State?
* What is scheduled to happen next?
* Which rules interpreted past Actions?
* Which revisions have been committed?
* Which projections are current?
* Can recovery resume without duplicating consequences?

Persistence is successful when the World continues with the same identity and history after infrastructure changes.

---

# Persistence Is Not Storage

Storage is a technical mechanism.

Persistence is a domain guarantee.

Possible storage mechanisms include:

* relational database;
* append-only log;
* object storage;
* key-value store;
* distributed database;
* embedded file;
* memory with external replication;
* multiple coordinated stores.

The Persistence Model MUST remain independent from storage technology.

---

# Database Is Not World

A database contains records representing World facts and materialized State.

The database itself is not the World.

A World may migrate between databases without changing identity.

A database may store multiple Worlds.

A World may use multiple storage systems.

Infrastructure topology MUST NOT define World identity.

---

# Persistence Responsibilities

The Persistence subsystem has several conceptual responsibilities.

```text id="per03"
Persist authoritative Events
Preserve ordering and revisions
Persist scheduled consequences
Materialize current State
Store snapshots
Track projection checkpoints
Preserve schema and rule versions
Verify integrity
Support backup and recovery
Support archival and retention
Support migration
```

These responsibilities MAY be implemented by different storage systems.

Their semantics MUST remain coherent.

---

# Authoritative Source

Every implementation MUST define which persisted records are authoritative.

Possible models include:

* Events are authoritative;
* Events and selected materialized State are jointly authoritative;
* transactional State is authoritative while Events preserve domain history;
* hybrid models by subsystem.

The conceptual distinction MUST remain explicit.

Nexus documentation assumes Events are the language of authoritative change.

An implementation MUST NOT leave ambiguity about which record wins when stores disagree.

---

# Authoritative Event History

Authoritative Event History is the durable ordered collection of committed World facts.

It MUST preserve:

* Event identity;
* Event Type;
* Event version;
* World identity;
* ordering scope;
* Stream revision;
* World Time;
* Recorded At time;
* Actor;
* Subjects;
* causation;
* correlation;
* payload;
* visibility classification;
* rule version where required;
* integrity metadata.

---

# Event Commit Durability

An Event MUST NOT be reported as authoritatively committed unless the runtime has satisfied its declared durability guarantee.

Possible durability levels may include:

* process memory;
* local durable storage;
* replicated durable storage;
* quorum commit;
* externally archived commit.

The implementation MUST document which level defines authoritative commit.

---

# Acknowledgement Boundary

The runtime MUST clearly distinguish:

```text id="per04"
Action received
Action validated
Events generated
Events durably committed
Projections updated
Observers notified
```

An Action response MUST NOT claim durable commit before the persistence boundary is satisfied.

---

# Event Append

Authoritative Event storage SHOULD be append-oriented.

Appending MUST enforce:

* Event identity uniqueness;
* Stream revision;
* expected revision;
* World context;
* schema validity;
* authorization of publisher;
* atomicity where required;
* integrity metadata.

---

# Append-Only Does Not Mean Never Corrected

Event records are immutable.

Historical interpretation may still be corrected through new Events.

Example:

```text id="per05"
Original Event
    remains

Correction Event
    is appended

Current Projection
    reflects corrected interpretation
```

Persistence MUST preserve both.

---

# Event Stream Persistence

Event Streams preserve ordered facts within a defined consistency scope.

Possible persisted Streams include:

* World;
* Entity;
* Aggregate;
* Contract;
* Crafting Process;
* Market;
* Boundary;
* Institution.

Stream identity and revision MUST remain stable.

---

# Stream Revision

Each committed Event in an ordered Stream SHOULD receive a monotonic revision.

Revision enables:

* optimistic concurrency;
* gap detection;
* replay;
* cache invalidation;
* synchronization;
* recovery.

Revisions MUST NOT be reused.

---

# Expected Revision

An Event append MAY require an expected current revision.

Example:

```text id="per06"
Expected Revision:
18

Current Revision:
18

Append succeeds.
```

If current revision differs, the Action MUST be rejected or reevaluated.

---

# Global Position

An implementation MAY assign a Global Position across all committed Events in one World or storage partition.

Global Position may support:

* projection replay;
* subscription cursors;
* archival;
* operational ordering.

A Global Position MUST NOT imply that every domain Event requires global total ordering.

---

# Partial Ordering

Persistence MUST preserve required ordering without inventing unnecessary global dependencies.

Independent Streams may progress concurrently.

Causal relationships and World Time may provide additional ordering information.

---

# Atomic Event Batch

One domain transition may produce multiple Events requiring atomic persistence.

Example:

```text id="per07"
GoodsOwnershipTransferred
PaymentTransferred
TradeCompleted
```

Either all Events in the authoritative batch commit, or none do.

The persistence layer MUST expose atomicity semantics explicitly.

---

# Transaction Boundary

A Transaction Boundary defines which changes must commit together to preserve invariants.

It may include:

* Event append;
* Stream revision update;
* idempotency record;
* Action outcome;
* outbox record;
* critical materialized State.

Transaction boundaries SHOULD remain as small as domain correctness permits.

---

# Database Transaction Versus Domain Transaction

A database transaction is an implementation mechanism.

A domain transaction is a meaningful consistency boundary.

They MAY align.

They are not conceptually identical.

---

# Action Outcome Persistence

For Actions requiring idempotency, the runtime SHOULD persist:

* Action ID;
* idempotency scope;
* processing status;
* committed Event IDs;
* result;
* rejection;
* expiration or retention.

This allows safe recovery after uncertain network outcomes.

---

# Idempotency Record

An Idempotency Record prevents one logical Action from producing duplicate consequences.

It MUST be written consistently with resulting Events where duplication would be harmful.

---

# Materialized State

Materialized State is persisted current State derived from authoritative changes.

It may include:

* Entity components;
* relationships;
* World topology;
* active Contracts;
* inventories;
* current ownership;
* schedules;
* Market Orders;
* Process State;
* World clock position.

Materialized State provides efficient access.

It MUST remain consistent with authoritative history according to the declared persistence model.

---

# Materialized State Is Not History

Current State cannot explain every causal path.

Example:

```text id="per08"
Current State:
Bridge exists.

History:
Who designed it?
Who contributed?
Which materials were used?
Was it repaired?
Why was it built?
```

Persistence MUST retain required historical facts separately.

---

# State Revision

Materialized State SHOULD identify the Event position or Stream revision it represents.

This allows the runtime to detect:

* stale State;
* incomplete projection;
* replay gaps;
* corruption;
* partial recovery.

---

# State Rebuild

The runtime SHOULD support rebuilding materialized State from authoritative Events where feasible.

If some State cannot be rebuilt, that State is partially authoritative and MUST be governed accordingly.

---

# Snapshot

A Snapshot is a persisted materialization of State at a known Event position.

Snapshots accelerate:

* World loading;
* Entity loading;
* historical reconstruction;
* replay;
* branching;
* testing;
* recovery.

Snapshots do not replace Event history.

---

# Snapshot Scope

A Snapshot may represent:

* entire World;
* one Entity;
* one Aggregate;
* one Boundary;
* one Process;
* one projection;
* one partition.

The scope MUST be explicit.

---

# Snapshot Metadata

A Snapshot SHOULD include:

```text id="per09"
Snapshot ID
World ID
Scope ID
Scope Type
Last Included Event
Stream Revision
Global Position
World Time
Snapshot Schema Version
Rule Version
Created At
Integrity Metadata
```

---

# Snapshot Consistency

A Snapshot MUST represent a coherent State at its declared Event position.

It MUST NOT combine unrelated revisions without explicit consistency semantics.

---

# Snapshot Creation

Snapshot creation MAY occur:

* periodically;
* after Event count threshold;
* after State size threshold;
* before migration;
* before archival;
* on administrative request;
* after major milestone;
* during graceful shutdown.

Snapshot creation SHOULD NOT block World execution longer than required.

---

# Snapshot Validation

A Snapshot SHOULD be validated before becoming eligible for recovery.

Validation may include:

* schema;
* checksum;
* Event position;
* World identity;
* decompression;
* deserialization;
* invariant checks;
* replay verification.

---

# Snapshot Retention

Implementations MAY retain:

* latest Snapshot only;
* rolling Snapshot history;
* milestone Snapshots;
* pre-migration Snapshots;
* archival Snapshots.

Retention policy MUST reflect recovery and historical requirements.

---

# Snapshot Corruption

If a Snapshot is corrupt, the runtime SHOULD fall back to:

* earlier valid Snapshot;
* full Event replay;
* replicated copy;
* backup.

A corrupt Snapshot MUST NOT silently become authoritative.

---

# Reconstruction

Reconstruction produces State from:

```text id="per10"
Initial State
    or
Valid Snapshot

plus

Subsequent ordered Events
```

The resulting State SHOULD match the historical authoritative State when deterministic requirements hold.

---

# World Reconstruction

World reconstruction MUST restore:

* World identity;
* World Time;
* Entities;
* relationships;
* topology;
* rules;
* scheduled consequences;
* current revisions;
* idempotency status where required;
* active Processes;
* institutional State.

---

# Entity Reconstruction

Entity reconstruction may use:

* Entity Snapshot;
* Entity Stream;
* relevant relationship Events;
* World-level Events;
* schema transformations.

Implementations MUST define how cross-Entity relationships are restored coherently.

---

# Reconstruction Order

Reconstruction SHOULD apply Events in authoritative Stream order.

Where State depends on multiple Streams, the implementation MUST define:

* coordination;
* Global Position;
* causal ordering;
* synchronization barrier;
* aggregate loading.

---

# Replay Purity

Reconstruction MUST NOT trigger live side effects.

During replay, the runtime MUST NOT:

* send external notifications;
* charge payment providers;
* create duplicate schedules;
* contact integrations;
* publish new authoritative Events;
* generate new randomness;
* execute AI decisions.

Replay applies existing facts.

---

# World Loading

Loading a World is infrastructure behavior.

It MUST NOT create a new World unless explicit World creation occurs.

A World loaded from persistence retains:

* identity;
* history;
* time;
* schedules;
* revision;
* rule context.

---

# Lazy Loading

Implementations MAY load only required parts of a World.

Possible units include:

* Entity;
* Boundary;
* Aggregate;
* partition;
* region;
* institution.

Lazy loading MUST preserve authoritative semantics.

An unloaded Entity still exists.

---

# Unloaded Is Not Absent

The runtime MUST distinguish:

* Entity does not exist;
* Entity exists but is not loaded;
* Entity is archived;
* Entity is terminated;
* Entity is inaccessible;
* Entity belongs to another partition.

---

# State Cache

Caches MAY store reconstructed or projected State.

Caches are non-authoritative unless explicitly designed otherwise.

Cache loss MUST NOT destroy World history.

---

# Cache Invalidation

Caches SHOULD use:

* revision;
* Event position;
* entity version;
* expiration;
* explicit invalidation.

Time-based expiration alone may be insufficient for authoritative correctness.

---

# Scheduled Consequence Persistence

Scheduled Consequences MUST survive process restart.

A persisted schedule SHOULD include:

* schedule identity;
* World identity;
* due World Time;
* target;
* evaluation type;
* causation;
* rule version;
* status;
* cancellation conditions;
* revision.

---

# Schedule Is Not Event

A persisted schedule records future evaluation.

It does not record future fact.

At due time, the runtime reevaluates Reality.

---

# Schedule Recovery

After restart, the runtime MUST identify schedules that became due while unavailable.

It MUST process them according to application-defined catch-up policy.

---

# Catch-Up Policy

Possible policies include:

* process every missed due evaluation in order;
* collapse repeated periodic evaluations;
* calculate deterministic elapsed consequence;
* delay until runtime resumes;
* mark missed and require intervention.

Policy MUST be explicit.

---

# Downtime Is Not Automatically World Pause

Infrastructure unavailability does not necessarily pause World Time.

Applications MUST define whether World Time:

* continues;
* pauses administratively;
* advances on recovery;
* follows external clock;
* follows logical simulation clock.

Persistence MUST preserve the chosen semantics.

---

# Time Recovery

On recovery, the runtime MUST reconcile:

* Wall Clock;
* persisted World Time;
* scheduled consequences;
* administrative pause State;
* last committed Event.

---

# Periodic Process Persistence

Long-running periodic systems SHOULD persist enough State to resume without duplicating or skipping consequences.

Examples include:

* weather;
* agriculture;
* production;
* markets;
* institutional processes;
* environmental decay.

---

# Projection Persistence

Projections MAY persist their current read models for performance.

A persisted projection SHOULD record:

* projection identity;
* schema version;
* World;
* observer or scope;
* last Event position;
* generated time;
* rebuild policy.

---

# Projection Checkpoint

A Projection Checkpoint identifies the latest authoritative Event processed.

Checkpoint updates SHOULD be atomic with projection changes when duplicate or missing application would cause inconsistency.

---

# Projection Rebuild

A projection MUST be rebuildable when its derived data is not authoritative.

Rebuild may use:

* Event history;
* materialized State;
* Snapshot;
* another authoritative projection.

---

# Projection Loss

Projection loss MUST NOT imply World loss.

The runtime rebuilds or recovers the projection.

---

# Write Model and Read Model

Nexus MAY separate:

* authoritative write model;
* materialized read models.

This resembles CQRS.

The conceptual distinction MUST not require separate deployment.

---

# Transactional Outbox

When committed Events must be delivered to external consumers, implementations SHOULD consider a transactional outbox or equivalent mechanism.

The outbox record SHOULD commit atomically with authoritative Event persistence.

This prevents:

* Event committed but never published;
* message published without Event commit.

---

# Outbox Delivery

Outbox delivery may be retried.

External consumers MUST support duplicate delivery.

---

# Inbox

External integration consumers MAY use an inbox or deduplication store to prevent repeated effects from duplicate messages.

---

# Durability

Durability defines which failures committed data survives.

The implementation MUST document its guarantees against:

* process crash;
* host failure;
* storage failure;
* network partition;
* region failure;
* operator error;
* software defect.

---

# Durability Is Not Availability

Durability means committed facts are preserved.

Availability means the runtime can currently serve requests.

A World may be durable but temporarily unavailable.

---

# Replication

Replication copies persisted data across storage locations.

Replication may improve:

* durability;
* availability;
* read capacity;
* disaster recovery.

Replication does not automatically guarantee consistency.

---

# Synchronous Replication

Synchronous replication may increase commit durability while increasing latency or reducing availability.

The chosen trade-off MUST be explicit.

---

# Asynchronous Replication

Asynchronous replication may lose recently committed data after primary failure unless the commit guarantee excludes replica durability.

The runtime MUST not overstate durability.

---

# Quorum

Distributed persistence MAY use quorum-based commit.

Quorum membership, consistency, and failure behavior MUST be defined.

---

# Split-Brain

The persistence architecture MUST prevent two partitions from independently committing conflicting authoritative history for the same consistency scope.

Possible strategies include:

* leader ownership;
* consensus;
* fencing tokens;
* leases;
* quorum;
* partition authority.

---

# Fencing

Fencing prevents a stale runtime instance from continuing authoritative writes after losing ownership.

Fencing SHOULD be used when failover may create concurrent writers.

---

# Single Writer

A Stream or partition MAY use a single authoritative writer.

Single-writer semantics simplify ordering and invariant enforcement.

They do not require one process for the whole World.

---

# Partitioning

Persistence MAY partition World data by:

* World;
* Boundary;
* Entity;
* Aggregate;
* region;
* Stream;
* institution;
* hash;
* domain.

Partitioning MUST preserve required consistency boundaries and causality.

---

# Partition Key

A partition key is an infrastructure decision.

It MUST NOT become immutable domain identity unless explicitly intended.

---

# Repartitioning

The system SHOULD support moving data between partitions without changing World or Entity identity.

Repartitioning MUST preserve:

* order;
* revision;
* history;
* ownership of writes;
* active schedules;
* subscriptions;
* integrity.

---

# Hot Partition

High activity may overload one partition.

The architecture MAY mitigate through:

* finer-grained Streams;
* locality;
* partition split;
* batching;
* projection separation;
* workflow redesign.

The runtime MUST NOT weaken invariants solely to hide hot partitions.

---

# Consistency

Persistence consistency guarantees MUST be explicit.

Possible scopes include:

* Event Stream;
* Aggregate;
* Entity;
* World;
* cross-World process.

Not every query requires the same consistency.

---

# Strong Consistency

Strong consistency may be required for:

* ownership transfer;
* currency spending;
* exclusive control;
* Contract acceptance;
* Process completion;
* identity creation;
* Stream append.

---

# Eventual Consistency

Eventual consistency may be acceptable for:

* search;
* analytics;
* public reputation projection;
* historical summary;
* Market index;
* map rendering;
* non-critical observer views.

---

# Read-Your-Writes

Clients may require read-your-writes behavior after Action commit.

The protocol MAY provide:

* resulting projection;
* revision;
* commit position;
* consistency token.

---

# Monotonic Reads

A Session SHOULD avoid observing older revisions after newer ones within the same projection scope unless historical access was requested.

---

# Stale Reads

Stale reads may be valid for projections.

They MUST expose revision or freshness where correctness depends on it.

---

# Backup

A Backup is a recoverable copy of authoritative persistence data.

Backups SHOULD include:

* Event history;
* critical materialized State;
* Snapshots;
* schedule records;
* identity registries;
* schema metadata;
* rule versions;
* encryption metadata where required;
* integrity manifests.

---

# Backup Is Not Replica

A replica supports availability or failover.

A Backup supports recovery from:

* corruption;
* operator error;
* malicious deletion;
* software defect;
* historical damage.

A failure may propagate to replicas.

---

# Backup Consistency

A Backup MUST represent a recoverable consistent point or provide enough logs to restore consistency.

---

# Backup Frequency

Backup frequency SHOULD derive from:

* acceptable data loss;
* Event volume;
* durability architecture;
* recovery objective;
* World importance;
* storage cost.

---

# Point-in-Time Recovery

Point-in-Time Recovery restores persistence to a selected historical commit position.

It may use:

* base Backup;
* transaction logs;
* Event history;
* Snapshots.

Recovery to an earlier point creates a historical divergence problem.

It MUST be handled explicitly.

---

# Recovery Point Objective

Recovery Point Objective defines the maximum acceptable loss of committed or acknowledged data.

The implementation MUST ensure acknowledgements do not promise stronger guarantees than recovery architecture provides.

---

# Recovery Time Objective

Recovery Time Objective defines the target time to restore World availability.

It influences:

* Snapshot frequency;
* replay length;
* replication;
* automation;
* operational design.

---

# Restoration

Restoration loads authoritative data from Backup or another durable source.

A restoration MUST validate:

* World identity;
* Event integrity;
* Stream revisions;
* Snapshot compatibility;
* schema versions;
* rule versions;
* schedule State;
* idempotency records;
* encryption availability.

---

# Restoration Is Not Silent Rewind

Restoring a production World to an earlier historical point may erase acknowledged events from current continuity.

This is a domain-significant operation.

Possible strategies include:

* declare recovered branch as new World lineage;
* append administrative restoration Events;
* reconcile lost external effects;
* preserve abandoned timeline;
* require human governance.

---

# Recovery Branch

A Recovery Branch is a new World history derived from an earlier point.

It MUST have explicit lineage.

It MUST NOT silently pretend later Events never existed when external observers acted upon them.

---

# Disaster Recovery

Disaster Recovery defines restoration after large-scale infrastructure loss.

It SHOULD document:

* authoritative sources;
* recovery order;
* World routing;
* identity preservation;
* schedule catch-up;
* integration reconciliation;
* external side effects;
* integrity verification.

---

# Corruption

Corruption is persisted data that cannot be trusted or interpreted correctly.

Possible corruption includes:

* invalid checksum;
* missing Event;
* duplicated revision;
* malformed payload;
* broken causal reference;
* impossible State;
* schema mismatch;
* unauthorized modification.

---

# Corruption Detection

The persistence system SHOULD detect:

* revision gaps;
* hash mismatch;
* invalid Event schema;
* duplicate Event ID;
* inconsistent Snapshot position;
* impossible invariant;
* missing encryption key;
* conflicting authoritative writers.

---

# Corruption Response

On detected corruption, the runtime SHOULD:

1. stop affected authoritative writes;
2. isolate scope;
3. preserve evidence;
4. identify last trusted position;
5. compare replicas and backups;
6. recover or reconstruct;
7. record administrative action;
8. verify resulting State.

It MUST NOT silently continue with uncertain history.

---

# Integrity

Persistence integrity ensures records remain complete, ordered, and unmodified except through authorized procedures.

Possible integrity mechanisms include:

* checksums;
* hashes;
* hash chains;
* signatures;
* append-only storage;
* immutable backups;
* audit records;
* access controls.

---

# Hash Chain

High-value Event Streams MAY chain Event hashes.

A chain may detect:

* deletion;
* insertion;
* reordering;
* modification.

Hash chains do not replace access control or backup.

---

# Digital Signature

Events or archival batches MAY be signed by authorized runtime identities.

Signatures may support:

* provenance;
* cross-system trust;
* tamper evidence;
* federation.

Key management is defined by security architecture.

---

# Integrity Manifest

Backup and archive sets SHOULD include an integrity manifest describing expected files, positions, hashes, schemas, and World identity.

---

# Audit Persistence

Security and administrative audit records SHOULD use persistence independent enough to detect unauthorized changes to World data.

Audit data is not necessarily part of public World history.

---

# Schema Evolution

Persisted structures evolve.

Schema evolution may affect:

* Event payloads;
* Snapshots;
* materialized State;
* projection stores;
* schedule records;
* idempotency records;
* identity registries.

Evolution MUST be explicit and versioned.

---

# Event Schema Evolution

Historical Event meaning MUST remain stable.

Older Event versions may be interpreted through:

* version-specific reducers;
* upcasters;
* migration;
* compatibility adapters.

---

# Snapshot Schema Evolution

Snapshots may require migration before loading.

If migration is unavailable, the runtime SHOULD reconstruct from older Snapshot plus Events or from full history.

---

# State Schema Evolution

Materialized State may be rebuilt when derived.

Authoritative State migrations require greater care.

---

# Upcasting

Upcasting transforms persisted older representation into a newer in-memory form.

It MUST preserve semantics.

It MUST NOT invent historical facts.

---

# Downcasting

Downcasting to older protocol or projection versions MAY omit new fields.

It MUST NOT misrepresent current authoritative meaning.

---

# Rule Evolution

World Rules change over time.

Persistence MUST preserve which rule version accepted or interpreted historical Events when deterministic replay requires it.

---

# Rule Activation

A new Rule version SHOULD become active through explicit administrative or World Event.

Example:

```text id="per11"
RuleVersionActivated
```

---

# Historical Rule Interpretation

Historical Events MUST NOT be silently reinterpreted under new Rules.

Replay may require:

* old reducer;
* compatibility logic;
* migration Event;
* historical Rule artifact.

---

# Migration

Migration transforms persisted representation or World State to a new supported form.

Migrations may be:

* online;
* offline;
* incremental;
* reversible;
* one-way;
* projection-only;
* authoritative.

---

# Migration Plan

A migration SHOULD define:

* source version;
* target version;
* affected Worlds;
* affected Streams;
* compatibility period;
* rollback;
* verification;
* performance impact;
* recovery;
* audit;
* client consequences.

---

# Online Migration

Online migration permits World operation during transition.

It may require:

* dual read;
* dual write;
* backfill;
* version routing;
* compatibility adapters;
* cutover;
* validation.

Dual write is high risk and requires reconciliation.

---

# Offline Migration

Offline migration suspends affected World writes.

Suspension MUST be explicit.

World Time behavior during migration MUST be defined.

---

# Migration Event

Domain-significant State changes caused by migration SHOULD produce explicit Events.

Pure representation migration may remain operational.

The distinction MUST be documented.

---

# Validation After Migration

Migration MUST validate:

* Event count;
* revisions;
* identities;
* invariants;
* Snapshot compatibility;
* scheduled consequences;
* Action idempotency;
* representative replay;
* checksums.

---

# Archive

Archival moves historical data to lower-cost or less immediately accessible storage while preserving retrieval.

Archived Events remain part of World history.

---

# Archive Boundary

An archive boundary may be based on:

* World Time;
* Event position;
* Stream inactivity;
* World lifecycle;
* legal retention;
* milestone.

---

# Archive Retrieval

The system SHOULD support retrieving archived history for:

* audit;
* replay;
* historical projection;
* dispute;
* AI context;
* research.

Latency may be higher.

---

# Cold World

A World with no active participants may be moved to lower-cost infrastructure.

Cold storage MUST preserve:

* identity;
* history;
* current State;
* schedules;
* rule versions;
* restoration capability.

---

# World Hibernation

Hibernation is an explicit infrastructure or administrative state reducing active resource use.

Hibernation MUST NOT imply World termination.

World Time behavior MUST be defined.

---

# Retention

Retention defines how long persisted information remains available.

Retention categories may include:

* permanent historical fact;
* reconstructable derived data;
* temporary operational record;
* security audit;
* personal data;
* ephemeral notification;
* expired idempotency key.

---

# Retention Policy

Every persisted category SHOULD define:

* purpose;
* authority;
* duration;
* deletion conditions;
* archival;
* legal basis where applicable;
* reconstruction capability;
* security classification.

---

# Permanent History

Some Events may be retained for the lifetime of the World.

Examples include:

* World creation;
* Entity creation;
* major topology changes;
* institutional founding;
* authored structures;
* Contract history;
* ownership history;
* rule activation.

Applications define significance.

---

# Derived Data Retention

Derived projections may be deleted and rebuilt.

Deleting them SHOULD NOT affect authoritative World continuity.

---

# Compaction

Compaction reduces persisted history volume.

Possible methods include:

* snapshot plus removal of replay-unnecessary Events;
* aggregation;
* tombstones;
* archival;
* semantic summary.

Compaction MUST NOT destroy facts required for:

* causality;
* provenance;
* reputation;
* legal history;
* deterministic replay;
* World memory.

---

# Semantic Compaction

Semantic Compaction replaces detailed Events with an authoritative summary Event or artifact.

It is a domain decision.

Example:

Thousands of low-level environmental measurements may become one validated seasonal summary if detailed history is no longer required.

This MUST be explicit and auditable.

---

# Event Deletion

Authoritative Event deletion SHOULD be rare.

It may be required for:

* privacy;
* legal order;
* invalid test data;
* security;
* corrupted uncommitted records.

Deletion MUST preserve integrity and audit where possible.

---

# Tombstone

A Tombstone records that data previously existed but is no longer available.

It may preserve:

* identity;
* category;
* deletion time;
* authority;
* reason;
* references;
* integrity position.

---

# Personal Data

Personal or platform data SHOULD be separated from durable World history where possible.

World Events SHOULD use World Entity identity instead of unnecessary Account identity.

---

# Erasure

Privacy requirements may require erasure or anonymization.

Possible strategies include:

* removing Account linkage;
* pseudonymizing Player identity;
* encrypting personal payload separately and destroying keys;
* replacing fields;
* retaining anonymous historical facts;
* restricting access.

Erasure MUST NOT silently corrupt Event ordering or references.

---

# Cryptographic Erasure

Sensitive fields MAY be encrypted with separable keys.

Destroying the key can render the data inaccessible while preserving Event envelope integrity.

Key lifecycle requires security governance.

---

# Anonymization

Anonymization replaces personal identity with non-identifying historical references.

Example:

```text id="per12"
Before:
Paulo built the northern bridge.

After:
A former participant built the northern bridge.
```

The Bridge and contribution remain in World history.

---

# Right to Correction

Personal or platform identity correction may require new records or corrected mappings.

Historical World facts should remain attributable to stable World identity where appropriate.

---

# World Deletion

Deleting an entire World is an administrative action with severe consequences.

It SHOULD require:

* explicit authority;
* confirmation;
* retention review;
* Backup policy;
* audit;
* grace period;
* dependency analysis.

---

# World Termination

World termination ends future authoritative evolution.

It does not necessarily delete history.

A terminated World may remain:

* archived;
* read-only;
* historically queryable;
* exportable;
* reproducible.

---

# Export

A World Export is a portable representation of sufficient persistence data to restore or inspect a World.

An Export SHOULD include:

* World identity;
* Event history or defined subset;
* current Snapshot;
* schema definitions;
* rule versions;
* schedule State;
* integrity manifest;
* metadata;
* compatibility information.

---

# Import

Import validates and introduces a World or branch into a Nexus deployment.

Import MUST NOT silently collide with existing World identity.

---

# Clone

Cloning creates a new World lineage from an existing State or history.

The clone MUST receive distinct World identity.

Lineage SHOULD reference the source.

---

# Branch

A Branch is a World lineage diverging from a specific historical position.

A Branch may support:

* simulation;
* testing;
* alternative governance;
* recovery;
* experiments.

Branches MUST NOT write into the original World history without explicit merge semantics.

---

# Merge

Merging divergent World histories is not generally automatic.

Conflicting facts cannot always be reconciled.

Any merge mechanism MUST be domain-specific and explicit.

---

# Fork

A Fork is a new World continuing independently from shared prior history.

Fork identity and origin MUST be explicit.

---

# Test World Persistence

Test Worlds SHOULD use the same conceptual persistence model as production Worlds.

They MAY use weaker durability.

Tests MUST NOT rely on direct State mutation that production forbids.

---

# Development Reset

Development environments MAY reset Worlds.

Reset MUST be explicit.

It MUST NOT resemble normal World lifecycle behavior.

---

# Observability

Persistence operations SHOULD expose operational metrics such as:

* append latency;
* Event throughput;
* replay duration;
* Snapshot size;
* projection lag;
* Backup age;
* replication lag;
* corruption detection;
* schedule backlog;
* storage growth;
* failed migrations.

Operational metrics are not World State.

---

# Persistence Health

The runtime SHOULD expose health separately for:

* Event commit;
* State materialization;
* projections;
* replication;
* Backup;
* archive;
* schedule recovery.

A healthy projection does not prove healthy authoritative persistence.

---

# Backpressure

If persistence cannot safely accept new commits, the runtime MUST apply backpressure or reject Actions.

It MUST NOT acknowledge Events that cannot meet declared durability.

---

# Degraded Mode

The runtime MAY enter degraded modes such as:

* read-only;
* no historical queries;
* delayed projections;
* no new Worlds;
* restricted administrative Actions.

Degraded mode MUST be explicit.

---

# Read-Only World

A World may become temporarily or permanently read-only.

Queries and observation may continue.

Actions producing authoritative change MUST be rejected.

---

# Persistence and AI

AI systems may consume persisted history and projections.

They MUST NOT bypass visibility or retention Rules.

Generated summaries are derived artifacts.

They MUST NOT replace authoritative history.

---

# Persistence and Reputation

Reputation derivation depends on retained evidence.

Compaction and deletion MUST consider reputation consequences.

Removing evidence may alter future reputation projections.

---

# Persistence and Knowledge

Knowledge State may depend on:

* acquisition Events;
* documents;
* institutional records;
* Entity memory;
* cultural archives.

Destroying a Knowledge artifact may change access without deleting historical truth.

---

# Persistence and Crafting

Crafting persistence MUST preserve:

* Processes;
* intermediate products;
* reserved materials;
* contributors;
* schedules;
* output provenance;
* defects;
* interruptions.

A restart MUST NOT return consumed inputs or erase unfinished work.

---

# Persistence and Economy

Economic persistence MUST protect against:

* duplicate payment;
* double spending;
* duplicate ownership;
* lost debt;
* lost Orders;
* repeated settlement;
* missing escrow.

Economic consistency boundaries often require stronger durability.

---

# Persistence and Network Protocol

The protocol relies on persistence for:

* Action status;
* idempotency;
* Session resume where durable;
* subscription cursors;
* Event positions;
* snapshots;
* uncertain outcome resolution.

A Client disconnect does not change persistence authority.

---

# Persistence Actions

Administrative persistence-related Actions may include:

```text id="per13"
CreateSnapshot
ArchiveWorld
RestoreWorld
ForkWorld
ActivateRuleVersion
BeginMigration
CompleteMigration
SuspendWorldWrites
ResumeWorldWrites
VerifyIntegrity
```

These Actions require elevated authority.

---

# Persistence Events

Possible Events or audit records include:

```text id="per14"
SnapshotCreated
WorldArchived
WorldRestored
WorldForked
MigrationStarted
MigrationCompleted
MigrationFailed
RuleVersionActivated
IntegrityViolationDetected
CorruptionIsolated
BackupVerified
WorldWriteSuspended
WorldWriteResumed
```

Some are domain Events.

Others may be operational audit Events.

The distinction MUST be explicit.

---

# Example: Process Restart

Before restart:

* World Stream revision: 12,440;
* Snapshot at revision: 12,000;
* 440 subsequent Events;
* active construction schedule;
* active Market Orders;
* pending debt deadline.

Recovery:

1. load Snapshot;
2. validate identity and integrity;
3. replay 440 Events;
4. restore Stream revisions;
5. restore schedules;
6. compare World Time;
7. evaluate due schedules;
8. resume authoritative writes.

The World keeps the same identity.

---

# Example: Duplicate Trade Submission

A Client submits:

```text id="per15"
Action ID:
trade_action_42
```

The runtime commits trade Events and Action outcome.

The response is lost.

The Client retries.

Persistence finds the existing Action outcome.

No second transfer occurs.

---

# Example: Projection Rebuild

A regional Market projection is corrupted.

Authoritative Events remain intact.

The runtime:

1. discards the projection;
2. loads its latest valid checkpoint or starts empty;
3. replays relevant Events;
4. verifies expected position;
5. resumes serving queries.

No World history is changed.

---

# Example: Snapshot Failure

The latest World Snapshot fails checksum validation.

The runtime loads the previous Snapshot and replays additional Events.

The corrupt Snapshot is isolated.

It does not become current State.

---

# Example: World Downtime

The runtime is unavailable for two hours.

World Time policy continues with Wall Clock.

On recovery:

* crop schedules are overdue;
* a Contract deadline passed;
* a shipment arrival is due.

The runtime evaluates due consequences in defined order.

It does not assume expected outcomes.

---

# Example: Privacy Erasure

An Account requests deletion.

Persistence separates:

* Account credentials;
* Player linkage;
* World Entity history.

The Account linkage is removed or anonymized.

World Events retain the historical Entity contribution without exposing personal identity.

---

# Example: Rule Migration

A new ownership Rule is introduced.

Historical Events retain old Rule version.

Current State is migrated through explicit administrative Events.

Replay before the activation point uses old Rules.

Replay after activation uses new Rules.

---

# Example: Recovery Branch

A severe corruption requires recovery from an earlier trusted point.

The system creates:

```text id="per16"
World:
world_1_recovered

Parent:
world_1

Branch Point:
event_9000
```

The abandoned history remains preserved for audit.

The recovered World does not silently claim continuity through Events it lost.

---

# Normative Requirements

The Persistence Model:

* MUST preserve stable World identity;
* MUST preserve stable Event identity;
* MUST preserve stable Entity identity;
* MUST preserve required Event ordering;
* MUST preserve Stream revisions;
* MUST preserve World Time;
* MUST preserve Event schema versions;
* MUST preserve rule versions where required;
* MUST persist scheduled consequences;
* MUST support reconstruction;
* MUST distinguish Events from State;
* MUST distinguish Snapshots from Events;
* MUST distinguish projections from authoritative persistence;
* MUST define authoritative source of truth;
* MUST define commit durability;
* MUST define recovery semantics;
* MUST support idempotent Action outcomes where duplicate consequences matter;
* MUST prevent unauthorized authoritative writes;
* MUST remain independent of one storage technology;
* MUST integrate with EARST.

Event persistence:

* MUST be immutable after commit;
* MUST enforce identity uniqueness;
* MUST enforce required revision checks;
* MUST preserve World context;
* MUST preserve sufficient facts for replay;
* MUST not acknowledge stronger durability than provided;
* MUST support atomic batches when domain invariants require them.

Snapshots:

* MUST identify their Event position;
* MUST identify schema version;
* MUST preserve World or Stream identity;
* MUST be validated before recovery;
* MUST NOT replace historical Events by default.

Recovery:

* MUST validate integrity;
* MUST restore schedules;
* MUST restore revisions;
* MUST restore World Time semantics;
* MUST avoid replaying external side effects;
* MUST not create duplicate World consequences;
* MUST preserve lineage when restoring or branching from older history.

Schema evolution:

* MUST be versioned;
* MUST preserve historical meaning;
* MUST not silently reinterpret Events;
* MUST provide migration or compatibility path for retained data.

Retention:

* MUST distinguish authoritative history from derived data;
* MUST preserve required provenance and causality;
* MUST define deletion and archival policies;
* MUST handle personal data explicitly.

The model SHOULD:

* support Event replay;
* support Snapshots;
* support projection rebuild;
* support point-in-time recovery;
* support archival;
* support integrity verification;
* support Backup validation;
* support tamper evidence;
* support transactional outbox;
* support action idempotency persistence;
* support online migration;
* support World branching;
* support read-only degraded mode;
* support partitioning without identity changes;
* support replication;
* support automated recovery testing.

The model MAY:

* use Event Sourcing;
* use relational storage;
* use object storage;
* use distributed logs;
* use multiple databases;
* use hash chains;
* use digital signatures;
* compact selected history;
* use cryptographic erasure;
* support cross-region replication;
* support cold World hibernation.

---

# Anti-Patterns

## Save Game Mentality

Treating the World as temporary memory periodically serialized.

Why it fails:

* persistence becomes secondary;
* acknowledged actions may be lost;
* recovery semantics remain undefined;
* schedules disappear.

---

## Database Equals World

Deriving World identity from database or host.

Why it fails:

Migration or failover changes domain identity.

---

## Snapshot as Source of History

Discarding Events after every Snapshot without evaluating historical requirements.

Why it fails:

* provenance disappears;
* reputation evidence disappears;
* causal explanation disappears;
* replay becomes impossible.

---

## Event Without Version

Persisting long-lived Events without schema version.

Why it fails:

Future runtimes cannot interpret history reliably.

---

## Rule Change Without Version

Applying current Rules to every historical Event.

Why it fails:

History changes meaning during replay.

---

## Acknowledge Before Commit

Telling a Client an Action succeeded before durable Event commit.

Why it fails:

The Client may act on a fact that disappears after failure.

---

## Projection as Authority

Using a read model as the sole authoritative source without explicit governance.

Why it fails:

Projection lag or rebuild can alter Reality.

---

## Schedule in Memory Only

Keeping future consequences only in process memory.

Why it fails:

Restart erases future World evolution.

---

## Restore Without Lineage

Rewinding a World and pretending discarded Events never existed.

Why it fails:

External observers and systems may already have acted upon them.

---

## Backup Equals Replica

Assuming replication protects against every corruption or operator error.

Why it fails:

Damage may replicate.

---

## Migration in Place Without Audit

Rewriting persisted data silently.

Why it fails:

Historical integrity and debugging are lost.

---

## Delete Inactive Entities

Removing Entities because they are no longer active.

Why it fails:

History, relationships, and provenance break.

---

## Wall Clock as Event Order

Using timestamps alone for authoritative ordering.

Why it fails:

Clock skew, concurrency, and equal timestamps create ambiguity.

---

## One Global Lock

Serializing every World Event through one universal consistency boundary.

Why it fails:

Scalability and locality collapse.

---

## No Fencing

Allowing a stale failed-over runtime to continue writes.

Why it fails:

Conflicting authoritative history may be committed.

---

## Replaying Side Effects

Calling external services while reconstructing State.

Why it fails:

Historical replay creates new real-world actions.

---

## Hidden Data Loss

Silently skipping corrupt Events or missing schedules.

Why it fails:

The World continues from unknown Reality.

---

## Compaction Without Domain Analysis

Deleting Event detail solely to reduce storage.

Why it fails:

Future systems may require causality, attribution, or historical evidence.

---

## Personal Data Everywhere

Embedding Account and legal identity in permanent World Events unnecessarily.

Why it fails:

Privacy, deletion, and separation become difficult.

---

# Architectural Consequences

## Worlds Survive Infrastructure

Processes, hosts, databases, and deployments may change without changing World identity.

---

## History Remains Explainable

Current State can be traced to committed facts.

---

## Recovery Becomes Deterministic

Snapshots, Events, versions, and schedules reconstruct coherent Reality.

---

## Clients Can Retry Safely

Persisted Action identity and outcomes prevent duplicate consequences.

---

## Time Survives Restart

Scheduled and overdue consequences remain part of the World.

---

## Projections Become Replaceable

Read models may be deleted and rebuilt without destroying World truth.

---

## Storage May Evolve

Implementation can migrate technologies while preserving conceptual guarantees.

---

## Privacy Becomes Governable

Platform identity and World history can follow separate retention rules.

---

## Distribution Remains Possible

Streams, partitions, revisions, and fencing support multiple authoritative execution units.

---

## Failure Becomes Explicit

Corruption, recovery, migration, and degraded mode become governed procedures rather than hidden behavior.

---

# Design Checklist

Before persisting a new concept, answer:

1. Is this authoritative fact, current State, Snapshot, projection, schedule, audit, or operational data?

2. Which World owns it?

3. Which identity and revision scope apply?

4. Which record is authoritative if stores disagree?

5. Must it survive process restart?

6. Must it survive host failure?

7. Which durability guarantee applies?

8. Which ordering must be preserved?

9. Does it require atomic persistence with other records?

10. Is idempotency required?

11. Can it be rebuilt from Events?

12. Does it require a Snapshot?

13. Which schema version applies?

14. Which rule version applies?

15. How is it migrated?

16. How is integrity verified?

17. How is it backed up?

18. How is it restored?

19. What happens if it is corrupt?

20. Which retention policy applies?

21. Can it be archived?

22. Can it be deleted?

23. Does it contain personal or sensitive data?

24. What happens during downtime?

25. How are overdue scheduled consequences handled?

26. Can multiple writers commit concurrently?

27. Which fencing or concurrency mechanism protects authority?

28. Can infrastructure topology change without changing World identity?

29. Can the World be reconstructed and explained from persisted data?

30. Does it preserve the Twelve Laws of Nexus?

---

# Relationship with EARST

EARST means Entity, Action, Resolution, State, and Time (`adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md`).

Event is not a separate EARST letter. Accepted Events are produced by Resolution and materialized into State through Reducers.

Persistence preserves the durable consequences of EARST.

```text id="per17"
Entity
    possesses persistent identity

Action
    receives durable identity when required

Resolution
    evaluates authorization and domain validity

Event
    becomes authoritative through commit

State
    is materialized and snapshotted

Time
    survives restart through World clocks and schedules
```

Persistence does not add another stage to EARST.

It ensures every accepted stage remains recoverable.

An Action may be forgotten if it produced no durable consequence.

A committed Event must not be forgotten by accident.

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
* `012_EVENTS.md`
* `013_NETWORK_PROTOCOL.md`

This document establishes the foundation for:

* `015_AI.md`
* `016_CLIENTS.md`
* `017_SECURITY.md`
* `018_TESTING.md`
* `019_ROADMAP.md`

---

# Final Statement

A World does not survive because one process keeps running.

It survives because its identity, facts, State, Time, and future consequences remain recoverable.

Events preserve what happened.

Snapshots preserve efficient starting points.

State preserves what is currently true.

Schedules preserve what must be reevaluated.

Backups preserve recovery.

Integrity preserves trust.

Infrastructure may fail.

Storage may migrate.

Processes may restart.

Observers may leave.

The World continues because persistence preserves Reality rather than merely storing data.

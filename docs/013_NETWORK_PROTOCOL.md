# Nexus Network Protocol

> **"The protocol carries intentions and observations. It never carries authority."**

---

* Project: Nexus
* Document: 013_NETWORK_PROTOCOL
* Status: Draft
* Version: 1.1
* Last Updated: 2026-07-14

---

# Abstract

This document defines the conceptual Network Protocol of the Nexus Runtime.

The protocol is the boundary through which Clients, integrations, administrators, artificial agents, and other external Participants communicate with the authoritative runtime.

The protocol does not define World Reality.

It transports:

* authentication context;
* Session operations;
* subscription requests;
* observer queries;
* Player intentions;
* Actions;
* Event projections;
* State projections;
* acknowledgements;
* errors;
* synchronization metadata.

Clients submit intentions.

The runtime authorizes and validates them.

The runtime produces authoritative Events.

Clients receive permitted projections of Reality.

The protocol MUST preserve this separation.

A message arriving from a Client is never authoritative merely because it is correctly formatted, authenticated, or delivered.

The Network Protocol exists to provide stable, versioned, secure, reconnectable, transport-independent communication without coupling Nexus to a specific graphical interface, programming language, serialization format, or network technology.

---

# Scope

This document defines:

* protocol boundaries;
* Participants, Clients, Sessions, and connections;
* transport independence;
* message envelopes;
* message categories;
* Actions;
* queries;
* subscriptions;
* Event projections;
* State projections;
* acknowledgements;
* error responses;
* authentication and authorization context;
* protocol versioning;
* capability negotiation;
* idempotency;
* correlation;
* sequencing;
* ordering;
* reconnect and resume;
* backpressure;
* rate limits;
* delivery semantics;
* visibility;
* privacy;
* protocol security;
* administrative communication;
* cross-World routing;
* interaction with EARST.

This document does not define:

* one mandatory transport;
* one mandatory serialization format;
* final cryptographic algorithms;
* database schemas;
* Event Store implementation;
* Client visual behavior;
* user-interface workflows;
* application-specific Action catalogs;
* platform billing;
* external identity provider implementation.

Those concerns belong to implementations, applications, or later documents.

---

# Core Position

The protocol obeys the following boundary:

```text id="net01"
Client
    sends
Intentions and Requests

Runtime
    performs
Authentication
Authorization
Validation
Execution

Runtime
    produces
Events and Projections

Client
    observes
Permitted Reality
```

The Client MUST NOT send authoritative Events.

The Client MUST NOT send final State.

The Client MUST NOT decide Action outcomes.

The runtime remains the sole authority.

---

# Definition of Protocol

The Nexus Network Protocol is the set of stable rules governing how external systems exchange structured messages with the runtime.

It defines:

* how a Session is established;
* how identity is associated with a connection;
* how Actions are submitted;
* how queries are requested;
* how subscriptions are created;
* how projections are delivered;
* how failures are represented;
* how messages are correlated;
* how compatibility is negotiated;
* how interrupted communication resumes.

The protocol defines communication semantics.

It does not define transport mechanics alone.

---

# Transport Independence

The conceptual protocol MUST remain independent of any one transport.

Possible transports include:

* WebSocket;
* TCP;
* QUIC;
* HTTP;
* local inter-process communication;
* message broker;
* terminal bridge;
* embedded runtime interface;
* future transports.

An implementation MAY support multiple transports simultaneously.

All transports MUST preserve the same authority and message semantics.

---

# Serialization Independence

The conceptual protocol MUST remain independent of one serialization format.

Possible formats include:

* JSON;
* MessagePack;
* CBOR;
* Protocol Buffers;
* FlatBuffers;
* custom binary encoding.

Serialization changes representation.

It MUST NOT change domain meaning.

---

# Protocol Layering

The protocol is conceptually divided into layers.

```text id="net02"
Application Semantics
        │
        ▼
Nexus Protocol Messages
        │
        ▼
Serialization
        │
        ▼
Transport
        │
        ▼
Network
```

Each layer has a different responsibility.

Application semantics define meaning.

Protocol messages define communication contracts.

Serialization encodes data.

Transport carries bytes.

The network delivers transport packets.

---

# Participant

A Participant is an external identity authorized to interact with Nexus.

A Participant may represent:

* human user;
* artificial agent;
* organization;
* administrative operator;
* automated service;
* integration;
* testing harness.

Participant identity MUST remain distinct from Client, Session, connection, and World Entity identity.

---

# Client

A Client is software communicating with Nexus.

Examples include:

* browser;
* terminal application;
* mobile application;
* desktop application;
* Discord integration;
* AI agent client;
* monitoring system;
* administrative console.

A Client MAY represent one or more Participants.

A Participant MAY use multiple Clients.

---

# Connection

A Connection is an active transport channel between Client and runtime.

A Connection is temporary.

Connection identity MUST NOT be used as persistent Player or Entity identity.

A Connection may terminate because of:

* network failure;
* Client shutdown;
* runtime restart;
* timeout;
* protocol error;
* administrative action.

Connection termination MUST NOT directly imply World Entity termination.

---

# Session

A Session is an authenticated communication context.

A Session MAY outlive one Connection.

It may contain:

* Session ID;
* Participant identity;
* Account identity;
* Player identity;
* Client identity;
* World membership;
* controlled Entity context;
* authorization scope;
* protocol version;
* negotiated features;
* resume position;
* expiration;
* security context.

A Session is temporary relative to Player and World history.

---

# Session Identity

Every Session MUST have stable identity for its valid lifetime.

Session identity MUST be opaque.

It MUST NOT encode credentials, secrets, or mutable domain state.

---

# Session Establishment

A generic Session establishment flow may include:

```text id="net03"
Transport Connected
        ↓
Protocol Hello
        ↓
Version Negotiation
        ↓
Authentication
        ↓
Authorization Context Established
        ↓
Session Created or Resumed
        ↓
World Context Selected
        ↓
Subscriptions Established
```

Applications MAY alter the exact workflow.

The protocol roles MUST remain explicit.

---

# Protocol Hello

A Client SHOULD begin with a protocol negotiation message.

The Hello message MAY include:

* supported protocol versions;
* supported serialization formats;
* Client type;
* Client version;
* supported compression;
* locale;
* resume token;
* known feature flags;
* transport capabilities.

The runtime responds with selected compatible settings.

---

# Version Negotiation

Client and runtime MUST negotiate a compatible protocol version before exchanging version-dependent messages.

If no compatible version exists, the runtime MUST reject the Session with an explicit compatibility error.

The runtime MUST NOT silently reinterpret incompatible messages.

---

# Capability Negotiation

A protocol capability is an optional communication feature.

Examples include:

* binary encoding;
* compression;
* resume support;
* batched projections;
* field masks;
* delta updates;
* streaming queries;
* client acknowledgements;
* localized text projections.

Capabilities MUST be negotiated explicitly.

They MUST NOT alter authoritative World Rules.

---

# Authentication

Authentication establishes the external identity of a Participant or system.

Authentication answers:

> Who is communicating?

Authentication does not authorize every Action.

Authentication mechanisms may include:

* token;
* certificate;
* signed challenge;
* external identity provider;
* local credentials;
* service identity.

Exact mechanisms belong to security implementation.

---

# Authorization

Authorization determines which protocol operations a Participant may request.

Authorization may govern:

* World access;
* Player identity;
* controlled Entity;
* observer scope;
* administrative operations;
* subscription visibility;
* Action categories;
* query access.

Authorization does not guarantee domain validity.

---

# Authorization Context

Every Action or sensitive request MUST be evaluated with authoritative authorization context.

The context MAY include:

* Participant;
* Account;
* Player;
* Session;
* controlled Entity;
* delegated authority;
* roles;
* World access;
* administrative scope.

Clients MUST NOT define their own authority through message fields.

---

# World Selection

A Session may interact with one or more Worlds according to application policy.

Every World-specific message MUST identify or inherit an unambiguous World context.

The runtime MUST reject messages with invalid or unauthorized World identity.

---

# Controlled Entity Selection

A Session may select one or more controlled Entities.

Selection does not grant control.

It identifies which existing control relationship the Client intends to use.

The runtime validates authority for every Action.

---

# Observer Context

A Session may establish an observer context defining:

* World;
* Player;
* controlled Entity;
* location;
* knowledge scope;
* administrative role;
* projection permissions;
* locale.

Observer context influences projections.

It MUST NOT change authoritative Reality.

---

# Message

A Protocol Message is one structured communication unit.

Messages MAY represent:

* request;
* response;
* Action;
* query;
* subscription;
* Event projection;
* State projection;
* acknowledgement;
* error;
* heartbeat;
* control message.

---

# Message Envelope

Every protocol message SHOULD use a common envelope.

Conceptually:

```text id="net04"
Message Envelope
├── Message ID
├── Message Type
├── Protocol Version
├── Session ID
├── World ID
├── Correlation ID
├── Causation ID
├── Sent At
├── Sequence
├── Idempotency Key
├── Payload
├── Compression
└── Integrity Metadata
```

Not every field is required for every message.

Required fields MUST be defined by message type.

---

# Message Identity

Every request or message requiring correlation, retry, or audit SHOULD have stable identity.

Message identity MUST remain distinct from:

* Action identity;
* Event identity;
* Session identity;
* Entity identity;
* Connection identity.

---

# Message Type

Message Type identifies protocol semantics.

Examples include:

```text id="net05"
protocol.hello
session.authenticate
session.resume
action.submit
query.execute
subscription.create
projection.state
projection.event
ack.received
error.response
```

Message Type naming SHOULD remain stable and versionable.

---

# Request

A Request asks the runtime to perform a protocol or application operation.

Examples include:

* authenticate;
* resume Session;
* execute query;
* create subscription;
* submit Action;
* acknowledge delivery;
* close Session.

A Request is not necessarily a World Action.

---

# Response

A Response describes the result of processing a Request.

A Response may contain:

* success;
* rejection;
* data;
* error;
* accepted Action identity;
* committed Event references;
* current revision;
* retry guidance.

A Response is not automatically a World Event.

---

# Action Message

An Action Message submits a requested World change.

It SHOULD contain:

* Action ID;
* Action Type;
* World ID;
* acting Entity;
* target identities;
* parameters;
* expected revisions;
* control context;
* idempotency key;
* correlation ID.

Example:

```text id="net06"
message_type: action.submit
action_id: action_123
action_type: world.entity.move
world_id: world_1
actor_entity: entity_42
payload:
  destination: boundary_forest
expected_revision:
  entity_42: 18
```

The Action remains an intention until runtime acceptance.

---

# Client Must Not Submit Events

The following pattern is prohibited:

```text id="net07"
message_type: event.publish
event_type: EntityMoved
```

Ordinary Clients MUST NOT publish authoritative domain Events.

Trusted internal systems MAY submit integration inputs or administrative requests.

The runtime still validates and produces authoritative Events.

---

# Client Must Not Submit State

Clients MUST NOT send authoritative State replacement.

Prohibited examples include:

```text id="net08"
player_position = forest
inventory = [...]
balance = 1000
```

Clients submit Actions expressing intended change.

---

# Query

A Query requests information without intending to mutate World State.

Examples include:

* nearby Entities;
* known inventory;
* public Market Orders;
* historical events;
* available Actions;
* controlled Entities;
* World metadata.

Queries SHOULD use read projections.

---

# Query Does Not Mutate Reality

A Query MUST NOT change authoritative World State.

If requesting information has a World consequence, the operation is an Action.

Example:

Opening a sealed archive may reveal information and affect history.

That is not merely a Query.

---

# Query Identity

Queries SHOULD have stable request identity for correlation and cancellation.

They do not necessarily require durable Action identity.

---

# Query Pagination

Queries returning large result sets MUST support bounded pagination, streaming, cursoring, or limits.

Clients MUST NOT be allowed to request unrestricted World State by default.

---

# Query Consistency

A Query SHOULD indicate or expose consistency expectations.

Possible modes include:

* latest available projection;
* at least revision;
* exact historical revision;
* eventually consistent;
* authoritative direct read;
* observer snapshot.

The protocol MUST NOT imply every Query is strongly consistent.

---

# Projection

A Projection is a read-oriented representation of authoritative State or Events.

Projection messages may contain:

* full snapshot;
* delta;
* Event projection;
* observer-specific description;
* query result;
* subscription update.

Projections are non-authoritative.

---

# State Projection

A State Projection represents current permitted State.

Examples include:

* current location;
* visible Entities;
* inventory;
* known reputation;
* Market view;
* Process status.

A State Projection SHOULD identify:

* projection type;
* scope;
* revision;
* source Event position;
* generated time;
* observer context.

---

# Event Projection

An Event Projection is an observer-safe representation of an authoritative Event.

It MAY:

* omit fields;
* replace identities with descriptions;
* localize text;
* aggregate internal Events;
* hide private data;
* transform internal Event Types into stable public contracts.

It MUST preserve the meaning exposed to the observer.

---

# Snapshot Projection

A Snapshot Projection provides a complete read model for a defined scope at one revision.

It may be used for:

* initial synchronization;
* reconnection;
* administrative inspection;
* historical view.

---

# Delta Projection

A Delta Projection communicates changes relative to a prior projection revision.

Deltas MAY reduce bandwidth.

They MUST identify their base revision.

A Client missing the base MUST request resynchronization.

---

# Subscription

A Subscription requests ongoing delivery of permitted projections.

A Subscription MAY filter by:

* World;
* Entity;
* Boundary;
* Event Type;
* projection type;
* Player context;
* query;
* correlation;
* time range.

---

# Subscription Identity

Every active Subscription MUST have stable identity within the Session or durable subscriber context.

Subscription identity enables:

* cancellation;
* resumption;
* acknowledgement;
* cursor tracking;
* diagnostics.

---

# Subscription Authorization

The runtime MUST authorize:

* subscription creation;
* filter scope;
* projected fields;
* historical replay;
* frequency;
* World access.

Authorization MUST be reevaluated when permissions change.

---

# Subscription Cursor

A Subscription Cursor identifies the last processed or delivered Event position.

Cursors support:

* resume;
* replay;
* gap recovery;
* acknowledgement;
* lag tracking.

A cursor MUST identify its ordering scope.

---

# Durable Subscription

A Durable Subscription preserves progress beyond a single Connection.

It may be used by:

* integrations;
* AI agents;
* administrative systems;
* persistent Clients.

Durable subscriptions require explicit authorization and retention.

---

# Ephemeral Subscription

An Ephemeral Subscription exists only for the current Session or Connection.

It may be suitable for:

* nearby events;
* transient UI;
* short-lived observation.

---

# Acknowledgement

An Acknowledgement confirms receipt or processing of a protocol message.

Acknowledgement semantics MUST be explicit.

Possible meanings include:

* message received;
* request accepted for processing;
* Action committed;
* projection processed;
* subscription position persisted.

These meanings MUST NOT be conflated.

---

# Receipt Acknowledgement

A Receipt Acknowledgement means the runtime or Client received the message.

It does not prove domain acceptance or durable commit.

---

# Action Acceptance Response

An Action Acceptance Response indicates the runtime accepted the Action for processing or committed its resulting Events.

The response MUST distinguish:

* queued;
* authorized;
* validated;
* committed;
* rejected.

---

# Commit Response

A Commit Response SHOULD include:

* Action ID;
* Event IDs;
* resulting revisions;
* correlation ID;
* commit position;
* projection guidance.

---

# Processing Acknowledgement

A consumer may acknowledge that it processed an Event projection.

This supports durable subscriptions.

It does not change World Reality.

---

# Error

A Protocol Error represents failure to process a message or request.

Errors MUST be structured.

They SHOULD include:

* error code;
* category;
* human-safe message;
* correlation ID;
* retryability;
* relevant revision;
* field path;
* diagnostic identifier.

Sensitive internal information MUST NOT be exposed.

---

# Error Categories

The protocol MUST distinguish at least:

* malformed message;
* unsupported version;
* authentication failure;
* authorization failure;
* domain rejection;
* concurrency conflict;
* rate limit;
* unavailable dependency;
* timeout;
* internal runtime failure;
* projection unavailable;
* Session expired.

---

# Domain Rejection

A Domain Rejection means the Action was understood and authorized but current Reality did not permit it.

Examples include:

* missing tool;
* inaccessible location;
* expired Offer;
* insufficient material;
* invalid lifecycle state.

Domain Rejection is not necessarily a protocol error.

It may be represented as an Action result.

---

# Concurrency Conflict

A Concurrency Conflict indicates that expected State or revision was stale.

The response SHOULD include enough safe information to allow Client reconciliation.

---

# Retryability

Errors SHOULD explicitly indicate whether retry may succeed.

Possible values include:

* do not retry;
* retry immediately;
* retry after delay;
* refresh State and retry;
* reauthenticate;
* resume Session;
* contact administrator.

---

# Correlation

Correlation links related messages, Actions, Events, and responses.

A Client request SHOULD include a correlation identifier when the operation spans multiple messages or systems.

The runtime SHOULD propagate it to resulting protocol responses and permitted projections.

---

# Causation

Protocol-level causation MAY link:

* response to request;
* Event projection to Action;
* follow-up message to prior Event;
* retry to original request.

Domain Event causation remains authoritative inside the runtime.

---

# Idempotency

Action submissions that may be retried MUST support idempotency.

A Client SHOULD provide:

* stable Action ID;
* idempotency key;
* Session or Participant scope.

The runtime MUST ensure that retrying the same logical Action does not produce duplicate authoritative consequences.

---

# Idempotency Scope

Idempotency keys MUST have explicit scope.

Possible scopes include:

* Participant;
* Session;
* World;
* Action Type;
* controlled Entity.

An implementation MUST define retention duration for idempotency records.

---

# Duplicate Request

When receiving a duplicate Action, the runtime SHOULD return the prior known outcome.

It MUST NOT reapply the Action solely because it arrived through another Connection.

---

# Ordering

Protocol message ordering is distinct from domain Event ordering.

A transport may preserve message order.

That does not guarantee Action commit order under concurrency.

Clients MUST rely on authoritative revisions and Event positions.

---

# Client Sequence

A Client MAY assign a monotonic sequence to outbound messages.

This may support:

* duplicate detection;
* gap detection;
* debugging;
* ordered input.

The runtime MUST NOT trust Client sequence as authoritative domain order.

---

# Server Sequence

The runtime MAY assign protocol sequence numbers for messages delivered on a Session or Subscription.

The sequence scope MUST be explicit.

---

# Event Position

Event projections SHOULD expose an authoritative Stream or Subscription position where permitted.

Clients use this for synchronization.

---

# Synchronization

Synchronization establishes a coherent Client projection from authoritative State and Event positions.

A generic flow may be:

```text id="net09"
Request Snapshot
    ↓
Receive Snapshot at Revision N
    ↓
Subscribe from Position N
    ↓
Apply Deltas or Event Projections
```

The protocol MUST prevent an unobservable gap between snapshot and subscription.

---

# Initial Synchronization

On entering a World or observer scope, a Client may receive:

* World metadata;
* Player context;
* controlled Entities;
* initial State Projection;
* Subscription cursor;
* available protocol features.

---

# Resynchronization

A Client MUST resynchronize when:

* revision gap detected;
* base delta unavailable;
* projection schema changed incompatibly;
* subscription retention expired;
* Session context changed;
* authorization changed;
* local cache corrupted.

---

# Resume

Resume restores a prior Session or Subscription after Connection interruption.

A Resume Request MAY include:

* Session resume token;
* last acknowledged positions;
* Subscription cursors;
* known projection revisions;
* Client instance identity.

The runtime validates whether resume is possible.

---

# Resume Token

A Resume Token MUST be:

* opaque;
* time-limited;
* revocable;
* bound to appropriate identity and security context;
* protected against tampering.

It MUST NOT contain unencrypted sensitive State unless explicitly designed and secured.

---

# Resume Failure

Resume may fail because:

* Session expired;
* authorization changed;
* cursor retention expired;
* token revoked;
* World unavailable;
* protocol version incompatible.

The Client then performs new Session establishment and resynchronization.

---

# Reconnection

Reconnection creates a new Connection.

It MAY resume an existing Session.

It MUST NOT create a new Player or World Entity automatically.

---

# Heartbeat

A transport MAY use heartbeat messages to detect liveness.

Heartbeat is infrastructure behavior.

It MUST NOT directly represent World Time or Entity life.

---

# Timeout

Timeouts may apply to:

* authentication;
* idle Connection;
* request processing;
* Action response;
* subscription acknowledgement.

A transport timeout MUST NOT automatically imply domain failure if the Action may already have committed.

Clients SHOULD query by Action ID after uncertain outcomes.

---

# Uncertain Outcome

A Client may lose connection after submitting an Action but before receiving the response.

The protocol MUST support querying Action status by stable Action identity.

The Client MUST NOT blindly submit a new Action with a different identity.

---

# Action Status

An Action Status query may return:

* unknown;
* received;
* pending;
* accepted;
* committed;
* rejected;
* failed before commit;
* expired.

The status MUST distinguish absence from committed outcome.

---

# Backpressure

The runtime and Client MUST support backpressure.

A Client may be unable to process unlimited projections.

Backpressure strategies MAY include:

* bounded buffers;
* acknowledgement windows;
* rate negotiation;
* projection aggregation;
* subscription pause;
* snapshot replacement;
* disconnection.

---

# Slow Consumer

A slow consumer MUST NOT block authoritative World execution indefinitely.

The runtime may:

* drop transient notifications;
* aggregate projections;
* require resynchronization;
* suspend subscription;
* disconnect Client.

Durable Event delivery follows explicit retention policy.

---

# Batching

Protocol messages MAY batch:

* Actions;
* queries;
* acknowledgements;
* Event projections;
* State deltas.

Batching MUST NOT imply domain atomicity unless explicitly defined.

---

# Atomic Action Batch

A Client MAY request an atomic batch only when the domain defines one valid consistency boundary.

The runtime decides whether atomicity is permitted.

A transport batch alone does not create atomic semantics.

---

# Compression

Compression MAY reduce bandwidth.

Compression MUST be negotiated.

Implementations MUST protect against decompression resource attacks.

---

# Payload Limits

The runtime MUST enforce limits on:

* message size;
* nesting depth;
* collection length;
* query complexity;
* batch size;
* subscription filters;
* text length;
* historical range.

Limits protect availability and predictability.

---

# Rate Limiting

Rate limits may apply to:

* authentication attempts;
* Action submission;
* queries;
* subscription creation;
* historical replay;
* administrative operations.

Platform rate limiting is distinct from World Action pacing.

---

# Action Pacing

World Rules may limit Action frequency through:

* duration;
* cooldown;
* fatigue;
* resource cost;
* concurrency;
* physical constraints.

Protocol rate limiting MUST NOT replace domain pacing.

---

# Priority

Some messages may have priority.

Examples include:

* Session revocation;
* critical administrative control;
* security warning;
* heartbeat;
* Action response.

Priority MUST NOT allow ordinary Clients to bypass World ordering or fairness.

---

# Fairness

The protocol SHOULD avoid giving advantages solely because of:

* higher message frequency;
* lower network latency;
* multiple Connections;
* retry spam;
* Client implementation details.

Application rules may define timing-sensitive behavior.

The runtime remains authoritative.

---

# Latency

Clients may optimistically predict presentation.

Prediction MUST NOT become authoritative.

The protocol SHOULD support correction and reconciliation.

---

# Client Prediction

A graphical Client MAY predict:

* animation;
* movement display;
* local UI response;
* pending Action state.

The Client MUST reconcile with authoritative Events or State projections.

---

# Reconciliation

Reconciliation compares Client projection with authoritative revision.

On divergence, the Client updates or rebuilds local representation.

The runtime does not compromise Reality to preserve Client prediction.

---

# Eventual Consistency

Some projections may be eventually consistent.

The protocol SHOULD indicate:

* projection revision;
* source position;
* generated time;
* consistency mode.

Clients MUST NOT assume all projections are current.

---

# Strong Consistency Request

Some queries or Actions may require an authoritative current read.

The runtime MAY offer stronger consistency at higher cost.

Consistency requirements MUST be explicit.

---

# Localization

Protocol domain data SHOULD remain language-neutral where possible.

Human-readable text may be:

* localized by Client;
* localized by projection service;
* provided as structured message key and parameters.

Authoritative Events SHOULD NOT depend on one presentation language.

---

# Structured Descriptions

Instead of sending only:

```text id="net10"
"You cannot enter the room."
```

the protocol SHOULD provide:

```text id="net11"
code: access_denied
reason: membership_required
boundary: archive_room
```

A Client may render appropriate text.

---

# Textual World Clients

Terminal or MUD-style Clients may prefer textual projections.

The runtime MAY provide text-oriented projections derived from structured State.

Text remains a representation.

It MUST NOT replace authoritative structured semantics.

---

# Command Parser

A text command parser may transform:

```text id="net12"
go north
```

into:

```text id="net13"
Action:
MoveEntity

Destination:
north_connection
```

Parser output remains an Action request.

The parser MUST NOT mutate World State.

---

# Natural Language Input

Artificial intelligence may translate natural language into proposed Actions.

The proposed Action MUST still pass:

* authentication;
* authorization;
* validation;
* EARST execution.

Natural language MUST NOT be treated as direct authoritative instruction.

---

# AI Client

An AI Client may:

* subscribe to projections;
* maintain local context;
* select Actions;
* query permitted information;
* explain decisions.

It follows the same protocol authority model as human Clients.

---

# Administrative Protocol

Administrative operations require a separate or strongly scoped protocol surface.

Examples include:

* suspend World;
* restore Entity;
* inspect Event history;
* revoke Session;
* activate rule version;
* perform migration;
* issue administrative correction.

Administrative messages MUST be:

* authenticated;
* authorized;
* audited;
* scoped;
* rate-limited;
* explicit.

---

# Administrative Action Versus Direct Mutation

Administrators SHOULD submit explicit administrative Actions.

They MUST NOT edit persistence directly during normal operation.

Emergency recovery procedures are exceptional and require audit.

---

# Protocol Visibility

Message visibility depends on:

* Session identity;
* Participant permissions;
* World membership;
* observer context;
* Entity control;
* knowledge;
* location;
* institutional role;
* privacy rules.

The runtime MUST enforce visibility before serialization.

---

# Field-Level Projection

The protocol MAY omit or transform fields for different observers.

Example:

Authoritative Event contains:

* shipment cargo;
* value;
* route;
* guards.

Public observer receives:

* shipment departed.

Recipient receives:

* cargo and expected arrival.

Administrator receives complete Event.

---

# Stable Public Contracts

External protocol contracts SHOULD remain more stable than internal domain representations.

The runtime MAY derive public projection messages from internal Events.

Internal refactoring MUST NOT unnecessarily break public Clients.

---

# Internal Protocol

Internal runtime components may use richer messages.

Internal contracts still require versioning when persisted or distributed across independently deployable components.

---

# Integration Protocol

External integrations may consume stable Integration Events and submit controlled requests.

They MUST NOT depend on private internal Event payloads by default.

---

# Cross-World Communication

Cross-World operations MUST be explicit.

A message targeting another World MUST identify:

* source World;
* destination World;
* authority;
* correlation;
* transfer semantics;
* failure behavior.

No protocol message may silently mutate two Worlds.

---

# Cross-World Transfer

Transferring an Entity or value between Worlds may require:

* export Event;
* serialization of allowed State;
* destination validation;
* import Event;
* identity mapping;
* compensation on failure.

Cross-World transfer MUST preserve historical boundaries.

---

# Federation

Multiple Nexus deployments MAY communicate through federation protocols.

Federation requires explicit trust, identity, Event, and consistency policies.

Federation is not assumed by the foundational protocol.

---

# Protocol Versioning

The protocol MUST support evolution.

Versioning may apply to:

* envelope;
* message type;
* payload schema;
* projection schema;
* authentication flow;
* subscription semantics;
* error codes;
* capabilities.

---

# Backward Compatibility

A compatible protocol change MAY include:

* optional field addition;
* new message type;
* new capability;
* new error code;
* additional projection field.

Clients MUST ignore unknown optional fields unless marked critical.

---

# Breaking Change

A breaking change includes:

* removing required field;
* changing semantic meaning;
* changing identity format incompatibly;
* changing acknowledgement semantics;
* changing ordering guarantees;
* changing authorization behavior;
* renaming message types without compatibility.

Breaking changes require a new protocol version or negotiated capability.

---

# Deprecation

Deprecated protocol features SHOULD include:

* deprecation version;
* replacement;
* removal target;
* migration guidance;
* telemetry.

The runtime SHOULD not remove supported versions without explicit policy.

---

# Unknown Fields

Clients and runtime SHOULD tolerate unknown optional fields.

They MUST reject unknown critical fields or unsupported critical capabilities.

---

# Feature Flags

Feature flags MAY control experimental protocol behavior.

They MUST NOT silently change core semantics for the same advertised protocol version.

---

# Protocol Registry

A Nexus implementation SHOULD maintain a Protocol Registry defining:

* message types;
* versions;
* payload schemas;
* direction;
* authorization;
* visibility;
* idempotency;
* ordering;
* response types;
* error codes;
* capabilities;
* deprecation.

---

# Schema Definition

Protocol schemas SHOULD be machine-readable when practical.

Schemas may support:

* validation;
* code generation;
* documentation;
* compatibility testing;
* fuzzing.

Machine-readable schemas do not replace semantic documentation.

---

# Error Code Registry

Error codes SHOULD be stable and documented.

Human-readable messages may change or be localized.

Clients SHOULD branch on error codes, not text.

---

# Security Boundary

Every protocol message crosses a trust boundary.

The runtime MUST treat Client input as untrusted.

Authentication does not make payloads trustworthy.

---

# Input Validation

The runtime MUST validate:

* schema;
* size;
* type;
* range;
* identity format;
* World context;
* authorization;
* references;
* revisions;
* domain rules.

Schema validation alone is insufficient.

---

# Replay Attack

The protocol MUST protect sensitive Actions against unauthorized replay.

Protections may include:

* Action identity;
* idempotency key;
* nonce;
* expiration;
* Session binding;
* signature;
* revision;
* authorization reevaluation.

---

# Message Integrity

Messages requiring integrity protection SHOULD use authenticated transport or message signatures.

Exact mechanisms belong to security architecture.

---

# Confidentiality

Sensitive protocol traffic SHOULD be encrypted in transit.

Private projections MUST not be sent to unauthorized Clients even over encrypted transport.

Encryption does not replace authorization.

---

# Session Revocation

The runtime MUST support Session revocation.

Revocation may occur because of:

* logout;
* credential compromise;
* moderation;
* authorization change;
* administrative action;
* expiration.

Revoked Sessions MUST no longer submit authorized operations.

---

# Permission Change

When authorization changes, the runtime SHOULD:

* update Session scope;
* terminate unauthorized subscriptions;
* reject future Actions;
* invalidate relevant resume tokens;
* remove no-longer-permitted cached projections through Client guidance.

---

# Secret Rotation

Credentials and cryptographic material SHOULD support rotation without changing Player or Entity identity.

---

# Audit

Security-sensitive protocol operations SHOULD produce audit records.

Examples include:

* authentication;
* authorization failure;
* Session creation;
* control change;
* administrative Action;
* access to private history;
* protocol abuse.

Audit records are not necessarily World Events.

---

# Abuse Prevention

The protocol SHOULD support defenses against:

* flooding;
* oversized payloads;
* expensive queries;
* subscription explosion;
* authentication brute force;
* malformed messages;
* resource exhaustion;
* Action spam;
* replay;
* unauthorized history scanning.

---

# Query Cost

Complex queries SHOULD have estimated or enforced cost.

The runtime MAY reject, limit, paginate, or asynchronously process expensive queries.

---

# Historical Access

Historical Event access may be:

* public;
* Player-scoped;
* Entity-scoped;
* institutional;
* administrative;
* restricted;
* delayed.

The protocol MUST enforce history visibility.

---

# Privacy

The protocol SHOULD minimize exposure of:

* Account identity;
* personal data;
* private Contracts;
* hidden Knowledge;
* private reputation;
* security metadata;
* internal topology;
* infrastructure details.

World-visible identity SHOULD be used where sufficient.

---

# Data Minimization

Messages SHOULD contain only fields required by the recipient.

Sending complete internal State and asking Clients to hide fields is prohibited.

---

# Logging Protocol Messages

Operational logs MUST avoid recording secrets and sensitive payloads unnecessarily.

Message identifiers and correlation metadata may be logged under policy.

---

# Determinism

Protocol transport timing MUST NOT become hidden domain randomness.

If arrival order affects domain outcome, authoritative ordering must be captured in accepted Events or runtime ordering decisions.

---

# Clock Handling

Client-provided timestamps MUST NOT be trusted as authoritative World Time.

They MAY be used for diagnostics, latency, or signed domain evidence where explicitly validated.

The runtime assigns authoritative World Time and commit time.

---

# Offline Client

An offline Client may queue intended Actions.

Queued Actions remain unvalidated until submitted.

The runtime evaluates them against current Reality.

The Client MUST expect rejection because the World changed.

---

# Offline Projection

A Client may cache projections.

Cached projections are historical observer state.

They MUST NOT be treated as current authority after reconnect.

---

# Example: Session Establishment

Client sends:

```text id="net14"
ProtocolHello
supported_versions:
- 1.0
- 1.1

capabilities:
- resume
- event_deltas
- compression
```

Runtime responds:

```text id="net15"
ProtocolAccepted
selected_version: 1.1
selected_capabilities:
- resume
- event_deltas
```

The Client authenticates.

A Session is established.

No World Entity is created merely because the connection succeeded.

---

# Example: Submitting Movement

Client submits:

```text id="net16"
Action:
MoveEntity

Action ID:
action_93

Actor:
entity_42

Destination:
forest_boundary

Expected Revision:
18
```

The runtime:

1. authenticates Session;
2. verifies control;
3. checks revision;
4. validates topology;
5. commits `EntityMoved`;
6. returns Event identity and new revision.

The Client updates representation from authoritative projection.

---

# Example: Lost Response

The Client submits `action_93`.

The runtime commits the Event.

The connection drops before response.

The Client reconnects and asks:

```text id="net17"
GetActionStatus:
action_93
```

The runtime returns the committed result.

The Client does not create a second Action.

---

# Example: Snapshot and Subscription

Client requests regional State.

Runtime returns:

```text id="net18"
Snapshot Revision:
540

State:
permitted regional projection
```

Subscription begins after position 540.

The Client receives later deltas.

No Event gap exists.

---

# Example: Slow Client

A Client stops acknowledging event projections.

The runtime reaches the subscription buffer limit.

Policy:

* suspend incremental delivery;
* send `ResynchronizationRequired`;
* discard transient buffered projections;
* preserve authoritative Event history.

The World continues.

---

# Example: Text Command Client

The Client sends:

```text id="net19"
go north
```

A parser resolves the command to:

```text id="net20"
MoveEntity
destination: northern_road
```

The runtime validates the structured Action.

The text itself never mutates Reality.

---

# Example: Unauthorized Projection

A Client requests complete private Contract history for another Entity.

The runtime authenticates the Session but denies authorization.

Response:

```text id="net21"
error_code: projection_access_denied
retryable: false
```

No private payload is serialized.

---

# Example: AI Client

An AI Client subscribes to permitted local projections.

It interprets events and chooses:

```text id="net22"
OfferTrade
```

The Action is processed through the same authorization and validation path as a human-controlled Entity.

The AI cannot submit `TradeCompleted`.

---

# Example: Protocol Upgrade

Client supports versions `1.0` and `1.1`.

Runtime supports `1.1` and `2.0`.

They negotiate `1.1`.

The runtime does not force `2.0`.

---

# Normative Requirements

The Nexus Network Protocol:

* MUST preserve server authority;
* MUST treat all Client input as untrusted;
* MUST distinguish Participant, Client, Session, Connection, Player, and Entity;
* MUST remain transport-independent at the conceptual level;
* MUST remain serialization-independent at the conceptual level;
* MUST support protocol version negotiation;
* MUST support structured message identity;
* MUST support correlation;
* MUST support Action identity;
* MUST support idempotent retries;
* MUST distinguish Requests, Actions, Queries, Events, Projections, and Notifications;
* MUST NOT allow ordinary Clients to publish authoritative domain Events;
* MUST NOT allow Clients to replace authoritative State;
* MUST enforce authorization before sensitive operations;
* MUST enforce projection visibility before serialization;
* MUST support reconnect and resynchronization;
* MUST distinguish delivery acknowledgement from Event commit;
* MUST expose structured errors;
* MUST support bounded payloads;
* MUST support backpressure;
* MUST remain independent of rendering;
* MUST integrate with EARST.

Actions submitted through the protocol:

* MUST identify their World;
* MUST identify their Action Type;
* MUST identify the acting Entity where applicable;
* MUST preserve stable Action identity when retries matter;
* MUST be authorized;
* MUST be validated against current Reality;
* MUST NOT become facts until resulting Events commit;
* MUST support expected revisions where concurrency requires them.

Projections:

* MUST be observer-specific;
* MUST identify revision or Event position when synchronization requires it;
* MUST remain non-authoritative;
* MUST not expose restricted fields;
* MUST support recovery from gaps or stale State.

Sessions:

* MUST have explicit lifecycle;
* MUST be revocable;
* MUST be separate from Connection identity;
* MUST not determine World Entity existence;
* MUST not silently grant control;
* MUST expire or rotate according to security policy.

Protocol evolution:

* MUST preserve explicit version semantics;
* MUST distinguish compatible additions from breaking changes;
* MUST provide stable error codes;
* MUST not silently reinterpret incompatible payloads.

The protocol SHOULD:

* support capability negotiation;
* support durable and ephemeral subscriptions;
* support snapshots and deltas;
* support resume tokens;
* support Action status queries;
* support machine-readable schemas;
* support compression;
* support structured localization;
* support field-level projections;
* support administrative separation;
* support integration contracts;
* support Client prediction and reconciliation;
* support query consistency modes;
* support protocol registries;
* support audit metadata.

The protocol MAY:

* use WebSocket;
* use HTTP;
* use QUIC;
* use binary serialization;
* use JSON;
* support federation;
* support cross-World communication;
* support signed messages;
* support offline Action queues;
* support multiple simultaneous Sessions;
* support multiple transports for the same World.

---

# Anti-Patterns

## Client Publishes Event

```text id="net23"
Client → EntityMoved
```

Why it fails:

The Client declares Reality instead of requesting change.

---

## Client Sends Final State

```text id="net24"
inventory = [...]
location = forest
currency = 1000
```

Why it fails:

Server authority is bypassed.

---

## Connection Equals Player

Using a socket identifier as persistent Player identity.

Why it fails:

Reconnection, multiple Clients, and Session continuity break.

---

## Connection Loss Equals Logout

Treating transport interruption as authoritative World departure.

Why it fails:

Infrastructure state becomes World Reality.

---

## Text Error Contract

Clients depend on human-readable error strings.

Why it fails:

Localization and wording changes break behavior.

---

## Authentication Equals Authorization

Allowing every authenticated Participant to perform every Action.

Why it fails:

Identity does not define scope.

---

## Projection Equals State Authority

Trusting a Client-submitted revision or cached projection as current Reality.

Why it fails:

Clients may be stale or malicious.

---

## Public Internal Events

Sending internal Event payloads directly to every Client.

Why it fails:

Privacy, stability, and implementation boundaries collapse.

---

## Snapshot Without Cursor

Sending State without a corresponding Event or revision position.

Why it fails:

The Client cannot safely begin incremental synchronization.

---

## Delta Without Base

Sending a delta without identifying the revision it applies to.

Why it fails:

Divergence cannot be detected.

---

## Retry With New Action ID

Creating a new Action identity after uncertain network outcome.

Why it fails:

Duplicate World consequences may occur.

---

## Heartbeat as World Time

Using transport liveness messages to advance World simulation.

Why it fails:

Reality becomes dependent on one Connection.

---

## Unlimited Query

Allowing Clients to request complete World State without bounds.

Why it fails:

Security and availability are compromised.

---

## Unversioned Protocol

Changing message payloads without version or capability negotiation.

Why it fails:

Clients and runtime interpret different meanings.

---

## Transport Order as Domain Order

Assuming packet arrival order defines authoritative Event order.

Why it fails:

Concurrency and distributed execution make transport order insufficient.

---

## Client-Side Secrecy

Sending sensitive data and relying on the Client not to display it.

Why it fails:

The information is already exposed.

---

## Exactly-Once Assumption

Assuming network delivery prevents duplicate processing.

Why it fails:

Retries and uncertain outcomes remain possible.

---

## UI-Coupled Protocol

Messages such as:

```text id="net25"
OpenCraftingWindow
UpdateHealthBar
ShowMayorModal
```

Why it fails:

Representation becomes coupled to the runtime.

---

# Architectural Consequences

## Clients Remain Replaceable

Terminal, browser, mobile, AI, and future Clients can communicate with the same runtime.

---

## Reality Remains Authoritative

No representation or connection controls World State.

---

## Reconnection Becomes Safe

Session resume, Action status, cursors, and snapshots prevent duplicate consequences.

---

## Protocol Evolution Becomes Governable

Version negotiation and registries allow long-lived Clients and Worlds.

---

## Privacy Is Enforced at the Boundary

Observers receive only permitted projections.

---

## AI Participation Remains Consistent

Artificial agents use the same Action and projection model as humans.

---

## Distribution Remains Possible

Transport and message semantics remain separate from runtime topology.

---

## Thin Clients Become Practical

Clients may focus on representation without duplicating domain logic.

---

## Multiple Interfaces Share One World

Text, graphics, accessibility tools, and administrative systems observe the same Reality.

---

# Design Checklist

Before adding a protocol message, answer:

1. Is this a Request, Action, Query, Projection, Event projection, Acknowledgement, Error, or control message?

2. Which direction does it travel?

3. Which identity sends it?

4. Which Session and World context apply?

5. Does it require authentication?

6. Which authorization scope applies?

7. Does it request change or observe State?

8. Is the Client accidentally declaring authoritative truth?

9. What stable message or Action identity is required?

10. Is idempotency required?

11. Which correlation and causation fields are needed?

12. Which protocol version defines the payload?

13. Which capabilities are required?

14. What are the payload limits?

15. Which ordering or revision scope applies?

16. What happens after Connection loss?

17. Can the operation be resumed?

18. Can the Client query uncertain Action outcome?

19. Which fields are visible to this observer?

20. Does the message expose internal implementation details?

21. Which structured errors may occur?

22. Is retry safe?

23. Does the operation require backpressure?

24. Is snapshot or delta synchronization needed?

25. Can another transport carry the same semantics?

26. Does it preserve the Twelve Laws of Nexus?

---

# Relationship with EARST

EARST means Entity, Action, Resolution, State, and Time (`adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md`).

Event is not a separate EARST letter. Accepted Events are produced by Resolution and materialized into State through Reducers.

The protocol exists outside the EARST Execution Model but provides its primary external entry and observation boundaries.

```text id="net26"
Client
    submits intention through protocol

Entity
    is identified as the World Actor

Action
    is authorized and validated

Resolution
    evaluates authorization and domain validity

Event
    is produced by the runtime

State
    is materialized

Time
    orders Reality

Protocol
    returns permitted projections
```

The protocol does not add another stage to EARST.

It transports intentions into EARST and observations out of it.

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

This document establishes the foundation for:

* `014_PERSISTENCE.md`
* `015_AI.md`
* `016_CLIENTS.md`
* `017_SECURITY.md`
* `018_TESTING.md`
* `019_ROADMAP.md`

---

# Final Statement

The Network Protocol is not Reality.

It is the border around Reality.

Across that border, Clients send intentions.

They ask questions.

They establish Sessions.

They subscribe to permitted observations.

The runtime authenticates.

The runtime authorizes.

The runtime validates.

The runtime decides.

Events become facts only inside the authoritative World.

Everything sent back to a Client is a representation of those facts.

Connections may fail.

Clients may disagree.

Messages may arrive twice.

Interfaces may change.

The World remains coherent because the protocol never confuses communication with authority.

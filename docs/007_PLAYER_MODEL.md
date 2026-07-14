# Nexus Player Model

> **"A player is not a special kind of entity. A player is an external source of agency."**

---

- Project: Nexus
- Document: 007_PLAYER_MODEL
- Status: Draft
- Version: 1.1
- Last Updated: 2026-07-14

---

# Abstract

This document defines the conceptual Player Model of the Nexus Runtime.

Nexus does not treat players as privileged objects inside the World.

A player is not a subclass of Entity.

A player is not a required inhabitant of every World.

A player is not the center of simulation.

Within Nexus, the term **Player** refers to an external participant capable of observing permitted World projections and submitting actions through one or more controlled Entities.

The World contains Entities.

External participants exercise agency through those Entities.

This separation allows Nexus to support:

* human participants;
* artificial agents;
* automated systems;
* administrative operators;
* shared control;
* temporary possession;
* multiple characters;
* non-character forms of participation;
* clients that observe without acting.

The Player Model exists to connect external agency to authoritative World Reality without granting clients or participants direct control over state.

---

# Scope

This document defines:

* the distinction between Player, Actor, Entity, Identity, Account, Session, and Client;
* external agency;
* entity control;
* player presence;
* embodiment;
* observation;
* perception;
* action submission;
* authorization;
* ownership versus control;
* shared and delegated control;
* disconnection;
* reconnection;
* player lifecycle;
* multiple controlled entities;
* player knowledge;
* privacy;
* player-specific projections;
* interaction with EARST.

This document does not define:

* authentication protocol implementation;
* password storage;
* network transport;
* database schemas;
* client rendering;
* artificial intelligence decision algorithms;
* detailed security controls;
* reputation calculations;
* skill progression;
* application-specific character creation.

Those concerns are addressed in later documents.

---

# Player Is Not Entity

A Player and an Entity are different concepts.

An Entity is part of World Reality.

A Player is an external source of agency.

The World may contain an Entity representing the Player's embodied presence, but the Player itself exists outside the World boundary.

Conceptually:

```text
External Participant
        │
        ▼
      Player
        │
        ▼
Control Relationship
        │
        ▼
      Entity
        │
        ▼
      World
```

The controlled Entity exists inside the World.

The Player does not.

This distinction MUST remain explicit.

---

# Why This Distinction Matters

Treating Player and Entity as the same concept creates several architectural problems.

It couples:

* authentication to World identity;
* network sessions to Entity lifecycle;
* player disconnection to Entity disappearance;
* human control to specific Entity types;
* account ownership to physical possession;
* client state to authoritative World State.

By separating Player from Entity, Nexus allows:

* one Player to control multiple Entities;
* multiple Players to control one Entity;
* an Entity to remain after a Player disconnects;
* control to transfer without replacing Entity identity;
* artificial and human agency to use the same action model;
* Players to observe Worlds without embodiment;
* one account to participate in multiple Worlds;
* one World Entity to exist without any Player.

---

# Terminology

The Player Model uses several distinct concepts.

They MUST NOT be treated as synonyms.

---

# Participant

A Participant is any external identity authorized to interact with Nexus.

A Participant may represent:

* a human;
* an organization;
* an artificial agent;
* an automated service;
* an administrator;
* a testing system;
* an integration.

Participant is the broadest external identity concept.

A Participant may never enter a World.

---

# Account

An Account is a persistent administrative identity used to access Nexus services.

An Account may contain:

* authentication credentials;
* access policies;
* account preferences;
* ownership records;
* subscriptions;
* administrative metadata;
* cross-World associations.

An Account is not a World Entity.

An Account MUST NOT be used directly as an Entity identifier.

A single Account MAY correspond to one or more Participants depending on application requirements.

---

# Player

A Player is a Participant currently or historically associated with interactive participation in a World.

A Player may:

* observe World projections;
* control one or more Entities;
* submit actions;
* receive events;
* possess observer-specific knowledge;
* maintain continuity across sessions.

A Player is not necessarily connected.

Player identity SHOULD survive disconnection.

---

# Actor

An Actor is the immediate source attributed to an Action.

An Actor may be:

* a Player-controlled Entity;
* an AI-controlled Entity;
* an environmental Entity;
* an institution;
* a scheduled system process;
* an administrative authority.

Actor answers:

> Who or what is attempting to act within the World?

A Player may cause an Entity to act.

The Actor recorded in the Action is normally the Entity, not the external Player.

The external Player MAY be preserved as initiating agency for audit and authorization.

---

# Entity

An Entity is a stable identity inside a World.

An Entity may be controlled by a Player.

It may also be:

* uncontrolled;
* autonomously controlled;
* collectively controlled;
* temporarily controlled;
* controlled by an institution;
* controlled by rules.

Control does not define Entity identity.

---

# Client

A Client is a software interface used to communicate with Nexus.

Examples include:

* terminal application;
* browser;
* native desktop application;
* mobile application;
* Discord integration;
* accessibility interface;
* AI interface;
* administrative console.

A Client is not a Player.

A Player may use multiple Clients.

Multiple Players may use the same Client installation.

Clients are non-authoritative observers and action transport mechanisms.

---

# Session

A Session is a temporary authenticated connection context.

A Session may include:

* Participant identity;
* Account identity;
* Player identity;
* Client metadata;
* World association;
* controlled Entity selection;
* authorization scope;
* connection state;
* expiration;
* cryptographic context.

A Session is temporary.

A Player is persistent.

An Entity is part of World Reality.

These lifecycles MUST remain independent.

---

# Persona

A Persona is an application-defined presentation or participation identity associated with a Player.

A Persona may include:

* public name;
* communication identity;
* social profile;
* preferences;
* presentation metadata;
* cross-Entity continuity;
* privacy settings.

A Persona is not automatically an Entity.

Applications MAY use Personas to represent continuity across multiple controlled Entities.

Nexus MUST NOT require every application to implement Personas.

---

# Embodiment

Embodiment is the relationship through which a Player experiences and acts through a World Entity.

An embodied Entity may represent:

* a person;
* an animal;
* a vehicle;
* a ship;
* an institution;
* a remote sensor;
* a settlement;
* a temporary avatar;
* a non-physical observer.

Nexus MUST NOT assume embodiment always means a humanoid character.

Embodiment is an application-level form of control and perception.

---

# Agency

Agency is the capacity to select and submit Actions.

Agency is external to Entity State.

An Entity does not automatically possess decision-making agency merely because it exists.

Agency may originate from:

* human decision;
* artificial intelligence;
* scripted automation;
* collective governance;
* scheduled simulation;
* administrative intervention.

Agency selects Actions.

The runtime validates them.

Agency MUST NOT directly mutate World State.

---

# Control

Control is an explicit relationship authorizing an external Participant to submit Actions on behalf of a World Entity.

Control answers:

> Which external agency may request that this Entity act?

Control MUST be distinct from:

* ownership;
* authorship;
* possession;
* physical containment;
* membership;
* responsibility;
* reputation.

A Player may control an Entity they do not own.

A Player may own an Entity they cannot currently control.

---

# Control Relationship

A Control Relationship SHOULD define:

* controlling Participant or Player;
* controlled Entity;
* control scope;
* granted actions;
* start time;
* expiration;
* delegation rules;
* revocation rules;
* authorization source;
* concurrency policy;
* audit context.

Control MAY be represented as an Entity when it has:

* lifecycle;
* permissions;
* delegation;
* history;
* conditions;
* multiple parties.

---

# Control Scope

Control MUST be scoped.

Examples of control scopes include:

* full action authority;
* movement only;
* communication only;
* economic transactions;
* administrative management;
* observation only;
* emergency control;
* temporary possession;
* delegated construction authority.

Nexus MUST NOT assume control is universal.

An application MAY grant different scopes to different Players over the same Entity.

---

# Ownership Is Not Control

Ownership is a World relationship.

Control is an authorization relationship between external agency and World participation.

Example:

```text
Paulo owns a ship.

Ana is currently authorized to pilot it.

Carlos is transporting cargo inside it.
```

The following facts may all be valid:

```text
Paulo owns Ship
Ana controls movement of Ship
Carlos controls Cargo Entity
```

Ownership MUST NOT automatically grant every action unless application rules explicitly define that consequence.

---

# Authorship Is Not Control

The creator of an Entity is not automatically its controller.

Example:

```text
Paulo built a bridge.
The city owns the bridge.
A maintenance institution controls repairs.
No Player controls traversal.
```

Authorship remains historical attribution.

It does not imply current authority.

---

# Control Is Not Identity

A Player controlling an Entity does not become that Entity.

A transfer of control MUST NOT replace:

* Entity identity;
* Entity history;
* Entity reputation;
* Entity relationships;
* Entity state.

Only the controlling agency changes.

This is essential for:

* vehicles;
* institutions;
* temporary avatars;
* succession;
* delegated work;
* shared infrastructure;
* artificial-to-human control transfer.

---

# Player Presence

Player Presence describes a Player's active participation context in a World.

Presence MAY include:

* connected;
* disconnected;
* observing;
* controlling;
* suspended;
* inactive;
* reconnecting;
* administratively blocked.

Presence is not necessarily World State.

Some aspects may belong to transport or session infrastructure.

However, if presence has domain consequences, those consequences MUST become explicit World events.

Example:

If a society treats a Player-controlled Entity differently after long absence, the relevant absence must be represented in authoritative World terms.

---

# Connection Is Not Existence

A Player connection is infrastructure state.

An Entity's existence is World State.

Disconnecting a Client MUST NOT automatically destroy or remove the controlled Entity.

Possible application policies include:

* Entity remains active under automation;
* Entity becomes inactive;
* Entity continues scheduled work;
* Entity enters a protected state;
* control is released;
* another Player takes control;
* the Entity remains physically present;
* the Entity returns to a designated location through explicit events.

The chosen policy MUST be explicit.

The runtime MUST NOT silently equate socket disconnection with World disappearance.

---

# Zero-Player Reality

A World may have zero connected Players.

This MUST NOT affect the validity of World Reality.

Entities continue existing.

Scheduled consequences continue being evaluated.

Environmental systems continue.

Institutions continue when their rules permit.

Player-controlled Entities follow application-defined offline behavior.

The World MUST NOT pause because no Players are connected.

---

# Player Lifecycle

A Player lifecycle is independent from Account, Session, and Entity lifecycles.

A generic lifecycle may include:

```text
Registered
    ↓
Authorized
    ↓
Associated With World
    ↓
Active
    ↓
Inactive
    ↓
Suspended
    ↓
Retired
```

Applications MAY define other states.

Player lifecycle changes MUST NOT silently mutate controlled Entities.

Entity effects require explicit World Actions and Events.

---

# Joining a World

Joining a World establishes participation context.

It MAY include:

* World access authorization;
* Player identity creation;
* Persona selection;
* observer permissions;
* controlled Entity association;
* initial knowledge projection;
* Session association.

Joining a World does not necessarily create an Entity.

Examples:

* a spectator joins without embodiment;
* an administrator observes;
* a Player resumes control of an existing Entity;
* a new Player receives a newly created Entity;
* a Player controls an institution rather than a character.

Entity creation, when required, MUST occur through authoritative World events.

---

# Leaving a World

Leaving a World means active Player participation ends.

It does not imply:

* Account deletion;
* Player deletion;
* Entity termination;
* loss of ownership;
* loss of reputation;
* removal from World history;
* immediate control revocation.

Application rules determine whether control persists, expires, or transfers.

All World consequences MUST be explicit.

---

# Reconnection

A Player SHOULD be able to reconnect without creating a new World identity.

Reconnection may restore:

* Session context;
* Player identity;
* control relationships;
* observer subscriptions;
* known projections;
* pending acknowledgements;
* last confirmed event position.

Reconnection MUST reconcile against authoritative World State.

The Client's cached state MUST NOT be treated as authoritative.

---

# Multiple Sessions

A Player MAY have multiple simultaneous Sessions.

Applications MUST define whether multiple Sessions may:

* observe simultaneously;
* control the same Entity;
* control different Entities;
* submit conflicting Actions;
* receive identical projections;
* use different Clients.

Concurrency behavior MUST be explicit.

The runtime MUST NOT assume one Session per Player.

---

# Multiple Controlled Entities

A Player MAY control multiple Entities.

Examples:

* a character and a vehicle;
* multiple sensors;
* an institution and a representative;
* a fleet;
* a group of workers;
* multiple characters in different Worlds.

The authorization model MUST define:

* which Entity is the Actor for each Action;
* which control relationship authorizes the Action;
* whether control can occur concurrently;
* how perceptions are combined or separated;
* which events each Session receives.

---

# Shared Control

Multiple Players MAY control one Entity.

Shared control is useful for:

* institutions;
* ships;
* settlements;
* organizations;
* large machines;
* collaborative construction;
* governance.

Shared control MUST define conflict resolution.

Possible policies include:

* action scopes;
* role-based authority;
* voting;
* command priority;
* locking;
* consensus;
* scheduled turns;
* delegated responsibility.

The runtime MUST NOT resolve shared control conflicts through unspecified arrival order when domain meaning requires stronger guarantees.

---

# Delegated Control

A Player MAY delegate control to another Participant.

Delegation SHOULD define:

* delegating authority;
* recipient;
* Entity;
* granted scope;
* duration;
* conditions;
* revocation;
* re-delegation permission.

Delegation MUST NOT exceed the delegator's own authority.

Delegation changes MUST be auditable.

When delegation affects World authority, it SHOULD be represented through domain events.

---

# Temporary Control

Control MAY be temporary.

Examples:

* piloting a vehicle;
* operating a crafting station;
* commanding a construction team;
* possessing a temporary avatar;
* acting as elected governor;
* emergency administration.

Temporary control SHOULD have explicit start and expiration conditions.

Expiration MUST NOT depend solely on Client behavior.

The authoritative runtime determines whether control remains valid.

---

# Control Transfer

Control transfer changes who may act through an Entity.

It MUST NOT directly alter Entity identity.

A control transfer may generate events such as:

```text
ControlGranted
ControlRevoked
ControlDelegated
ControlTransferred
ControlExpired
```

The exact event domain depends on whether control is represented inside World Reality or administrative authorization.

Security-sensitive control changes MUST remain auditable.

---

# Observation

Observation is the act of receiving a representation of World Reality.

A Player MAY observe without controlling any Entity.

Observation is constrained by:

* authorization;
* World membership;
* Entity perception;
* location;
* knowledge;
* communication systems;
* privacy;
* administrative role;
* application rules.

Observation MUST use projections.

Observers MUST NOT receive complete authoritative state unless explicitly authorized.

---

# Perception

Perception is World-constrained observation through an Entity or other authorized context.

Perception answers:

> What can this Player currently know through this participation context?

Perception may depend on:

* controlled Entity location;
* sensory capabilities;
* equipment;
* environmental conditions;
* language;
* prior knowledge;
* social relationships;
* communication channels;
* concealment;
* access permissions.

Perception is not equivalent to Client rendering.

The runtime determines permitted information.

The Client presents it.

---

# Player Knowledge

Player Knowledge represents information a Player has legitimately acquired.

It is distinct from:

* complete World truth;
* Entity skills;
* public history;
* Client cache;
* current perception.

Examples include:

* discovered locations;
* recognized identities;
* learned languages;
* known recipes;
* remembered events;
* known relationships;
* political information;
* market knowledge.

Player Knowledge MAY persist across controlled Entities if the application defines the Player as the continuity boundary.

Alternatively, knowledge MAY belong entirely to embodied Entities.

This decision MUST be application-defined.

Nexus MUST support both models.

---

# Participant Knowledge Versus Entity Knowledge

Applications must decide where knowledge resides.

## Entity Knowledge

Knowledge belongs to the World Entity.

Useful when:

* memory is biological or physical;
* control may transfer;
* different characters have separate knowledge;
* artificial and human agency alternate;
* knowledge can be damaged or altered in-world.

## Player Knowledge

Knowledge belongs to the external Player participation identity.

Useful when:

* one Player controls multiple representations;
* application continuity exists beyond characters;
* accessibility requires cross-Entity continuity;
* meta-level discovery is intentional.

## Hybrid Knowledge

Some knowledge belongs to the Entity.

Some belongs to the Player.

The separation MUST be explicit.

Applications MUST NOT accidentally leak Entity-restricted knowledge through Player-level projections.

---

# Identity Recognition

A Player may observe an Entity without knowing its stable identity.

Example:

```text
Authoritative Entity:
entity_42

Player projection:
an unknown traveler
```

Later, recognition may allow:

```text
Paulo, builder of the northern bridge
```

The runtime MUST distinguish:

* Entity existence;
* Player awareness;
* Player recognition;
* presentation name;
* authoritative identifier.

Clients SHOULD NOT receive stable identifiers when doing so would violate concealment or privacy rules.

---

# Action Submission

A Player submits an Action through a Session and a control context.

An Action SHOULD identify:

* World;
* acting Entity;
* requested operation;
* target Entities where relevant;
* parameters;
* control authorization;
* expected revisions where required;
* correlation identifier;
* Player initiation metadata;
* Session context.

Conceptually:

```text
Player
    │
    ▼
Session
    │
    ▼
Control Authorization
    │
    ▼
Entity Action
    │
    ▼
EARST Resolution
```

The Player requests.

The Entity acts.

The runtime decides.

---

# Player Intent and Entity Action

A Player's input may not map directly to one domain Action.

Example:

```text
Player input:
"Travel to the northern market"
```

This may produce:

* route selection;
* multiple movement Actions;
* scheduled travel;
* vehicle control;
* permission checks.

The Client or application layer may interpret high-level Player intent.

Authoritative World changes still occur through explicit Actions and Events.

The runtime MUST NOT treat free-form Player input as authoritative fact.

---

# Action Attribution

Actions may require multiple forms of attribution.

Example:

```text
Initiating Player:
player_123

Acting Entity:
entity_456

Client Session:
session_789

Delegated By:
player_321
```

These identities answer different questions:

* Who requested the action?
* Which Entity acted in the World?
* Through which connection?
* Under whose authority?

The event model SHOULD preserve the attribution required for:

* auditing;
* authorization;
* reputation;
* accountability;
* dispute resolution;
* security analysis.

---

# Action Authorization

Before domain validation, the runtime MUST verify that the Player is authorized to request the Action through the selected Entity.

Authorization may consider:

* Account status;
* Player status;
* Session validity;
* control relationship;
* delegation;
* action scope;
* Entity state;
* World access policy;
* administrative restrictions.

Authorization and domain validation are distinct.

Example:

A Player may be authorized to control a character.

The Action may still fail because the character lacks the required tool.

---

# Authorization Versus Validation

Authorization asks:

> May this Player request this Action through this Entity?

Validation asks:

> Does current World Reality permit the Action?

Both must succeed before a World Event is produced.

Conceptually:

```text
Player Request
      │
      ▼
Authorization
      │
      ▼
Domain Validation
      │
      ▼
Domain Event
```

Authorization failures may produce security audit records without becoming public World Events.

Domain rejections may become observable World Events when meaningful.

---

# Rejected Actions

Rejected Actions are expected.

Examples include:

* missing authority;
* insufficient control scope;
* stale Entity version;
* unreachable target;
* missing tool;
* invalid state;
* conflicting action;
* prohibited local rule.

The system MUST distinguish:

* authentication failure;
* authorization failure;
* domain rejection;
* concurrency conflict;
* malformed request;
* infrastructure failure.

These outcomes have different meanings and MUST NOT be collapsed into one generic error.

---

# Player-Caused Events

A World Event caused by Player action SHOULD preserve:

* acting Entity;
* initiating Player when required;
* control context;
* causal Action;
* World Time;
* relevant targets;
* correlation.

Public projections MAY omit external Player identity when the Entity identity is the appropriate World-visible actor.

The World may know:

```text
Entity Paulo cut Tree
```

The security audit may additionally know:

```text
Account X initiated the action through Session Y
```

These are different information domains.

---

# Player Reputation

Player Reputation and Entity Reputation MUST remain distinguishable.

A World may assign reputation to:

* the controlled Entity;
* the Player's persistent Persona;
* an Account;
* an organization;
* a public identity;
* a role.

In most World interactions, reputation SHOULD attach to World identities rather than hidden external Accounts.

Account-level reputation MAY be used for platform trust and abuse prevention.

The detailed reputation model is defined in `008_REPUTATION.md`.

---

# Player Skills

Skills SHOULD normally belong to World Entities, not external Players.

This preserves:

* embodiment;
* continuity of Entity history;
* control transfer;
* separate character development;
* in-world consequences.

Applications MAY define Player-level knowledge or capabilities when appropriate.

The distinction MUST remain explicit.

The detailed skill model is defined in `009_SKILLS.md`.

---

# Player Death

Nexus does not assume every World implements death.

When an application defines Entity death, Player identity MUST remain separate from Entity lifecycle.

Possible policies include:

* Player controls another Entity;
* Entity becomes permanently terminated;
* Entity enters another lifecycle state;
* control remains during incapacitation;
* Player becomes observer-only;
* new embodiment is created;
* Player participation ends.

The runtime MUST NOT prescribe one universal death model.

Death is an Entity lifecycle event.

It is not an Account or Player deletion event.

---

# Player Creation

A Player identity may be created independently from World embodiment.

Creation MAY establish:

* persistent Player identifier;
* Account association;
* default permissions;
* World membership;
* Persona;
* privacy settings.

Player creation MUST NOT automatically create a World Entity unless the application requires it.

World Entity creation MUST follow EARST and authoritative World rules.

---

# Character Creation

Character creation is an application concept.

Nexus MUST NOT require:

* classes;
* levels;
* races;
* fixed professions;
* combat attributes;
* visual appearance;
* predetermined skills.

An application MAY allow Players to create an Entity by specifying permitted initial properties.

The runtime validates creation rules and emits appropriate Entity creation Events.

---

# No Class Selection

Nexus philosophy requires identity to emerge through actions.

The Player Model MUST NOT assume class selection as a foundational concept.

Applications built on Nexus SHOULD avoid asking Players to define long-term identity before participating in the World.

Initial configuration MAY describe:

* presentation;
* origin;
* physical traits;
* starting location;
* accessibility preferences.

It SHOULD NOT permanently determine profession, social role, or behavioral identity.

---

# Offline Behavior

Player-controlled Entities may remain in the World while the Player is disconnected.

Applications MUST define offline behavior explicitly.

Possible strategies include:

* inactive but present;
* controlled by limited automation;
* continuing assigned work;
* protected under local rules;
* vulnerable to World events;
* moved through an explicit logout Action;
* placed under institutional custody;
* transferred to delegated control.

Offline behavior MUST NOT be implemented as hidden Client-side assumptions.

All World consequences remain authoritative.

---

# Logout

Logout is a request to end active participation.

It may cause:

* Session termination;
* control release;
* observer subscription termination;
* Entity state transition;
* scheduled control expiration;
* domain-specific departure Actions.

A lost network connection is not necessarily a valid logout Action.

Applications MUST distinguish graceful logout from unexpected disconnection when this affects World Reality.

---

# Idle Players

A connected but inactive Player is still an observer.

Idle status MAY be infrastructure state.

It becomes World State only when application rules assign domain meaning to inactivity.

Examples:

* governance quorum;
* ritual participation;
* work assignment;
* vehicle operation;
* communication presence.

The runtime MUST avoid treating Client inactivity as a universal World rule.

---

# Spectators

A Spectator is a Player or Participant authorized to observe without controlling a World Entity.

Spectator access MAY be:

* public;
* delayed;
* filtered;
* location-scoped;
* event-scoped;
* administrative;
* replay-based.

Spectators MUST NOT receive information beyond their permitted projection.

Spectator mode MUST NOT make the Client authoritative.

---

# Administrative Participants

Administrators may require powers unavailable to ordinary Players.

Administrative Actions MUST remain explicit.

They MUST be:

* authenticated;
* authorized;
* auditable;
* scoped;
* attributable;
* reversible where possible.

Administrators MUST NOT mutate persistence directly outside EARST unless performing documented recovery or migration procedures.

Administrative authority does not make the Client authoritative.

The runtime remains the decision-maker.

---

# Moderation

Moderation actions may affect:

* communication;
* Player participation;
* Account status;
* control relationships;
* visibility;
* access to Worlds;
* Entity behavior under platform rules.

Moderation state and World state MUST remain distinguishable.

For example:

Suspending an Account may prevent further Actions.

It does not automatically erase the Account's prior World history or terminate every associated Entity.

---

# Privacy

External Player identity may contain sensitive information that does not belong in World Reality.

The runtime MUST distinguish:

* public World identity;
* Player identity;
* Account identity;
* legal identity;
* Client identity;
* Session identity.

World Events SHOULD contain only the identity information required for domain meaning.

Security audit records MAY contain additional attribution under appropriate access controls.

Clients MUST NOT receive private Player or Account data merely because they observe a World Entity.

---

# Player Data Boundaries

Player-related data may exist in different domains.

## Platform Data

Examples:

* authentication;
* billing;
* legal consent;
* account recovery;
* abuse records.

## Participation Data

Examples:

* World membership;
* control authorization;
* Persona;
* preferences;
* known Worlds.

## World Data

Examples:

* controlled Entity actions;
* Entity reputation;
* authored objects;
* memberships;
* history.

These domains SHOULD have explicit boundaries.

A deletion requirement in one domain MUST NOT silently corrupt another domain's history.

---

# Player Deletion and Historical Integrity

Deleting a Player or Account creates tension between privacy and World history.

The system SHOULD support anonymization or pseudonymization where historical facts must remain.

Example:

```text
Original:
Paulo built the northern bridge.

After required anonymization:
A former participant built the northern bridge.
```

The Entity and event history may remain while external Account linkage is removed.

Detailed retention and erasure policies are defined in persistence and security documents.

---

# Player Projections

A Player Projection is a read model tailored to a Player's permitted understanding.

It may include:

* perceived surroundings;
* known Entity identities;
* available Actions;
* inventory;
* communication;
* history;
* control scopes;
* pending decisions;
* reputation;
* knowledge.

A Player Projection MUST NOT be treated as authoritative state.

Available Action lists are advisory.

The runtime MUST validate every submitted Action against current reality.

---

# Available Actions

A Client may display Actions currently believed to be available.

Availability is derived from:

```text
Entity State
+
World Rules
+
Relationships
+
Control Scope
+
Player Knowledge
+
Current Context
```

Capabilities alone do not guarantee Action availability.

A displayed Action may become invalid before submission due to concurrent World change.

The runtime remains authoritative.

---

# Capabilities and Player Control

A Player does not gain permission merely because an Entity structurally supports an Action.

For an Action to succeed, at least three conditions may need to hold:

```text
Entity participation is meaningful
+
Player is authorized to control the Entity
+
World rules permit the Action
```

This preserves the distinction between:

* composition;
* control;
* rules;
* current reality.

The Entity System may expose semantic participation.

The Player Model defines external authority.

The World rules determine actual validity.

---

# Concurrency

Multiple Players may submit Actions affecting the same Entities.

The runtime MUST preserve authoritative ordering and invariants.

Concurrency strategies MAY include:

* optimistic concurrency;
* aggregate serialization;
* partition ownership;
* action queues;
* conflict detection;
* explicit coordination.

A Client MUST be prepared for an Action to be rejected because World Reality changed after the projection was received.

---

# Duplicate Actions

Network retries may submit the same Player Action more than once.

Actions SHOULD carry idempotency or correlation identifiers where duplication would cause invalid consequences.

The runtime MUST define whether an Action is:

* idempotent;
* safely repeatable;
* unique;
* sequence-dependent.

Duplicate transport delivery MUST NOT automatically create duplicate World facts.

---

# Action Rate

Players may submit Actions faster than the World permits.

Applications MAY define:

* action durations;
* cooldowns;
* queues;
* concurrency limits;
* physical constraints;
* economic costs;
* social restrictions.

Rate limiting for platform protection and domain pacing are distinct concerns.

Both SHOULD be explicit.

---

# Communication

Communication is a form of Player Action mediated through World systems.

Communication may be:

* local speech;
* private messaging;
* institutional communication;
* written text;
* signals;
* broadcasts;
* delayed messages;
* translated speech.

Nexus MUST NOT assume universal communication.

Communication may depend on:

* location;
* language;
* knowledge;
* equipment;
* network entities;
* social relationships;
* World rules.

Communication events may contribute to World history when appropriate.

---

# Player Interaction

Meaningful Player interaction occurs through World systems.

Examples include:

* trade;
* construction;
* communication;
* governance;
* cooperation;
* conflict;
* teaching;
* ownership;
* contracts;
* shared control;
* reputation.

The Player Model MUST NOT introduce interaction that bypasses World Reality.

For example, a trade interface cannot transfer authoritative ownership directly.

It submits Actions that the runtime validates.

---

# Teaching and Knowledge Transfer

A Player-controlled Entity may teach another Entity when World rules permit.

Teaching is not direct Player metadata mutation.

It is a World interaction.

Possible events include:

```text
InstructionStarted
KnowledgeDemonstrated
TechniquePracticed
KnowledgeAcquired
```

External Players select participation.

World Entities acquire knowledge.

---

# Institutions and Player Agency

Players may exercise agency through collective Entities.

Examples:

* voting for an organization;
* managing a market;
* governing a settlement;
* directing a ship;
* controlling a company;
* administering communal resources.

Collective agency may require:

* multiple Players;
* roles;
* permissions;
* consensus;
* quorum;
* delegation;
* temporary authority.

The acting Entity in World history may be the institution, while Player attribution remains available for audit or reputation.

---

# Artificial Agency

Artificial intelligence may control Entities through the same control and Action model.

AI systems MUST NOT mutate World State directly.

An AI controller:

1. receives permitted projections;
2. chooses an Action;
3. submits it on behalf of an Entity;
4. receives resulting Events.

Human and artificial agency may differ in authorization and perception.

They share the same authoritative World rules.

---

# Switching Agency

Control of an Entity may switch between:

* human Player;
* AI controller;
* automated routine;
* institution;
* no controller.

The transition MUST be explicit.

The Entity remains the same.

This supports:

* offline automation;
* takeover;
* succession;
* autopilot;
* administrative recovery;
* temporary possession.

---

# Player as Observer of History

Players may access historical projections.

Access may depend on:

* public records;
* Entity memory;
* institutional archives;
* discovered evidence;
* ownership;
* reputation;
* permissions.

The complete event history is not automatically public.

World history is authoritative.

Player-accessible history is a projection.

---

# Player Continuity

Continuity determines what persists across Sessions and controlled Entities.

Applications SHOULD explicitly define continuity for:

* identity;
* knowledge;
* reputation;
* social relationships;
* ownership;
* permissions;
* communication history;
* preferences.

Nexus MUST NOT assume all continuity belongs either to the Player or to the Entity.

Different applications may choose different boundaries.

---

# Example: Human-Controlled Character

External identities:

```text
Account:
account_1

Player:
player_1

Session:
session_1
```

World identity:

```text
Entity:
entity_42
```

Relationships:

```text
player_1 controls entity_42
entity_42 located_in village_square
entity_42 owns tool_7
entity_42 member_of builders_guild
```

Action:

```text
Initiating Player:
player_1

Acting Entity:
entity_42

Action:
ContributeMaterial
```

World Event:

```text
MaterialContributed
actor_entity: entity_42
project: bridge_3
```

The Account is not part of public World Reality.

The acting Entity receives World attribution.

---

# Example: Shared Ship Control

Entity:

```text
Ship:
entity_ship_1
```

Players:

```text
Player A:
movement control

Player B:
navigation control

Player C:
cargo control
```

A movement Action requires:

* valid movement control;
* navigational destination;
* World traversal rules;
* ship operational state.

No single Player owns all authority.

The Ship remains one Entity.

---

# Example: Player Disconnects

Initial state:

```text
Player controls Farmer Entity.
Farmer Entity is tending crops.
```

The Player disconnects unexpectedly.

Application policy:

* control becomes inactive;
* assigned agricultural process continues;
* no new discretionary Actions are selected;
* Entity remains in the World;
* crops continue through scheduled consequences.

The disconnection does not remove the Entity.

When the Player reconnects, they observe the resulting World.

---

# Example: Institution Acts

Players vote through governance mechanisms.

The vote authorizes a City Entity to impose a market tax.

Action:

```text
Actor Entity:
City

Authorized By:
Governance Decision

Action:
EnactTaxPolicy
```

Event:

```text
TaxPolicyEnacted
```

Individual Player votes remain causally traceable.

The institution is the World-visible Actor.

---

# Example: Observer Without Embodiment

A Participant joins as a researcher.

They receive:

* delayed public events;
* regional economic projections;
* no private Entity state;
* no ability to submit World Actions.

The Participant is a Player or observer according to application terminology.

No World Entity is created.

The World remains unchanged by observation.

---

# Normative Requirements

A Nexus Player:

* MUST be modeled separately from World Entities;
* MUST NOT directly mutate World State;
* MUST interact through authorized Actions;
* MUST retain identity independently of Sessions;
* MUST NOT be equated with a Client;
* MUST NOT be equated with an Account;
* MUST NOT automatically disappear when disconnected;
* MUST use explicit control relationships to act through Entities;
* MUST receive observer-specific projections rather than unrestricted state;
* MUST be subject to authorization before domain validation.

The Player Model:

* MUST distinguish agency from Entity identity;
* MUST distinguish ownership from control;
* MUST distinguish connection state from World existence;
* MUST support zero-player Worlds;
* MUST support reconnection;
* MUST support multiple Sessions where application policy allows;
* MUST support multiple controlled Entities;
* MUST support observer-only participation;
* MUST preserve authoritative Player action attribution;
* MUST remain independent of specific character models;
* MUST remain independent of graphical interfaces;
* MUST integrate with EARST.

The Player Model SHOULD:

* support delegated control;
* support temporary control;
* support shared control;
* support external Player identity anonymization;
* preserve security audit attribution;
* keep Player knowledge distinct from complete World truth;
* define offline behavior explicitly;
* allow human and artificial agency to use the same action path.

The Player Model MAY:

* support Personas;
* support cross-World Players;
* support multiple Accounts per Participant;
* support Player-level knowledge;
* support institutional control;
* support non-embodied participation;
* support administrative agency.

---

# Anti-Patterns

## Player as Entity Subclass

Example:

```text
Entity
└── LivingEntity
    └── Player
```

Why it fails:

* external agency becomes confused with World identity;
* Session lifecycle leaks into World lifecycle;
* artificial and shared control become difficult;
* non-character participation becomes impossible.

---

## Socket Equals Player

Treating one network connection as one Player.

Why it fails:

* reconnection creates identity problems;
* multiple Clients become impossible;
* Session expiration becomes Player deletion;
* infrastructure state gains domain meaning accidentally.

---

## Disconnect Equals Entity Removal

Removing an Entity because its Player lost connection.

Why it fails:

* World Reality depends on network availability;
* persistence is violated;
* interaction history becomes inconsistent;
* offline consequences disappear.

---

## Ownership Equals Control

Allowing every owner to perform every Action through an Entity.

Why it fails:

* ownership, possession, delegation, and authority are distinct;
* institutions and vehicles require scoped control;
* shared assets become difficult to model.

---

## Client-Side Authority

Allowing the Client to decide movement, inventory changes, or Action outcomes.

Why it fails:

* observers create conflicting realities;
* security is compromised;
* replay becomes unreliable;
* World consistency is lost.

---

## Universal Player Knowledge

Sending complete authoritative state to every Player.

Why it fails:

* perception rules become cosmetic;
* privacy fails;
* hidden information leaks;
* Clients become responsible for secrecy.

---

## Character-Centric Runtime

Assuming every Player controls exactly one humanoid character.

Why it fails:

* institutions, vehicles, observers, AI, shared control, and abstract Worlds become special cases.

---

## Account Identity in Public World History

Exposing private or administrative identities as World-visible Actors.

Why it fails:

* privacy boundaries collapse;
* World identity becomes coupled to platform identity;
* anonymization becomes difficult.

---

## Hidden Offline Behavior

Allowing disconnected Entities to behave through undocumented special logic.

Why it fails:

* World rules become unpredictable;
* history cannot explain outcomes;
* Players cannot reason about absence.

---

## Class Selection as Player Foundation

Requiring Players to choose permanent professions or archetypes before participating.

Why it fails:

* identity becomes configuration;
* emergent development is weakened;
* the Nexus philosophy is violated.

---

# Architectural Consequences

## Players Are Replaceable Sources of Agency

Human, artificial, and institutional controllers can use the same authoritative Action path.

---

## Entities Outlive Sessions

World identity remains stable through connection changes.

---

## Control Becomes Expressive

Delegation, shared authority, temporary operation, and collective governance become possible.

---

## Clients Remain Thin

Clients display projections and transport intentions.

They do not own World rules.

---

## Privacy Boundaries Improve

Account, Player, Persona, Session, and Entity identities remain separate.

---

## Worlds Support Non-Character Participation

Observers, institutions, vehicles, and abstract agents can participate without architectural exceptions.

---

## Offline Worlds Remain Coherent

Entity behavior during Player absence is defined by World policy rather than network state.

---

# Design Checklist

Before introducing Player-related behavior, answer:

1. Is this information part of Account, Player, Session, Client, Persona, or Entity state?

2. Does it belong inside World Reality?

3. Which Entity acts?

4. Which external Player or Participant initiated the Action?

5. Which control relationship authorizes the Action?

6. Is ownership being confused with control?

7. What happens when the Player disconnects?

8. What happens when multiple Sessions submit Actions?

9. Can multiple Players control this Entity?

10. Can control be delegated or revoked?

11. What knowledge may the Player perceive?

12. Does the projection expose hidden authoritative state?

13. Which identity receives reputation or skill consequences?

14. How is the Action audited?

15. Does this behavior work with artificial agency?

16. Does it preserve the Twelve Laws of Nexus?

---

# Relationship with EARST

The Player Model does not add another dimension to EARST.

It defines how external agency enters the model.

```text
Player
    authorizes and initiates

Entity
    acts within the World through

Action
    expresses requested change evaluated by

Resolution
    verifies authorization, validation, and World Rules, producing

Event
    when a fact is accepted and materialized through a Reducer into

State
    representing resulting Reality across

Time
    orders participation and consequence
```

Authorization and domain validation remain distinguishable inside Resolution.

The EARST Execution Model remains authoritative.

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

This document establishes the foundation for:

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
* `019_ROADMAP.md`
* `020_CREATURES.md`

---

# Final Statement

A Player is not the World.

A Player is not an Entity.

A Player is not a Client connection.

A Player is an external source of agency that observes permitted Reality and requests Actions through controlled Entities.

The Entity exists inside the World.

The Player may arrive.

The Player may leave.

The World continues.
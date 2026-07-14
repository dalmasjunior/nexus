# Nexus Entity System

> **"Everything that exists has identity. Everything else is composition."**

---

* Project: Nexus
* Document: 006_ENTITY_SYSTEM
* Status: Draft
* Version: 1.1
* Last Updated: 2026-07-14

---

# Abstract

This document defines the conceptual Entity System of the Nexus Runtime.

An Entity is anything within a World that requires stable identity across time.

Entities do not define behavior through inheritance or specialized runtime classes.

They are composed from explicit data, capabilities, relationships, lifecycle state, and history.

The Entity System exists to provide a uniform model for representing:

* players;
* artificial agents;
* animals;
* plants;
* items;
* structures;
* vehicles;
* organizations;
* settlements;
* institutions;
* environmental systems;
* contracts;
* abstract world concepts.

Nexus does not require every value to be an Entity.

A value becomes an Entity only when independent identity, lifecycle, relationships, history, or attribution are required.

The purpose of the Entity System is not to reproduce a traditional Entity Component System.

Its purpose is to provide a coherent identity model for persistent worlds.

---

# Scope

This document defines:

* Entity identity;
* the distinction between entities and values;
* entity composition;
* properties;
* components;
* capabilities;
* relationships;
* lifecycle;
* ownership;
* provenance;
* aggregation;
* entity references;
* consistency requirements;
* interaction with the EARST Execution Model.

This document does not define:

* player-specific rules;
* reputation algorithms;
* skill progression;
* event storage;
* database schemas;
* network serialization formats;
* rendering;
* artificial intelligence behavior;
* implementation-specific memory layouts.

Those concerns are defined in later documents.

---

# Definition of an Entity

An Entity is a persistent identity within a World.

An Entity answers:

> What specific thing is this?

Two entities may have identical properties and still remain distinct.

For example:

* two iron swords may have the same material and quality;
* two trees may have the same species and age;
* two buildings may have the same structure;
* two organizations may have the same rules.

They remain different because each has an independent identity, history, state, and set of relationships.

An Entity MUST have a stable identifier.

Its identifier MUST remain stable throughout its lifecycle.

An Entity MAY change every property it possesses while preserving its identity.

---

# Entity Identity

Entity identity is the foundation of the Entity System.

An Entity identifier MUST be:

* unique within its World;
* stable across process restarts;
* stable across persistence restoration;
* independent of display names;
* independent of current location;
* independent of ownership;
* independent of implementation memory addresses.

An Entity identifier MUST NOT encode mutable domain information.

Examples of unsuitable identifiers include:

```text
tree-in-northern-forest
paulo-currently-in-village
sword-owned-by-ana
building-at-coordinate-12-9
```

These identifiers become invalid when reality changes.

A stable identifier SHOULD be opaque.

Example:

```text
entity_01J4ZT8R3WYXK5P4C9H7M2N6AB
```

The runtime MAY use any identifier format that preserves stability and uniqueness.

---

# Identity Is Not Presentation

An Entity identifier is not a display name.

Display names may:

* change;
* be translated;
* be duplicated;
* be hidden;
* depend on observer knowledge;
* be generated dynamically.

The runtime MUST distinguish stable identity from presentation.

Example:

```text
Entity ID:
entity_42

Possible representations:
- Paulo
- the northern blacksmith
- an unknown traveler
- a hooded figure
- the builder of the old bridge
```

All representations may refer to the same Entity.

---

# Identity Is Not Type

Entity identity answers:

> Which thing?

Entity type answers:

> What kind of thing?

These concerns MUST remain distinct.

An Entity MAY change classification during its lifecycle without changing identity.

Examples:

* a seed becomes a plant;
* a settlement becomes a city;
* an individual becomes a citizen;
* a construction site becomes a completed structure;
* an informal group becomes an institution.

The runtime MUST NOT require identity replacement merely because classification changes.

---

# Entities and Values

Not every domain concept requires identity.

A Value represents information defined entirely by its attributes.

Examples include:

* quantity;
* temperature;
* color;
* material composition;
* duration;
* coordinates;
* weight;
* currency amount;
* probability;
* quality rating.

Two Values with the same attributes are interchangeable.

Two Entities with the same attributes are not.

Example:

```text
5 kilograms of iron
```

may be represented as a Value when its origin and lifecycle are irrelevant.

However, a specific forged blade made from that iron is an Entity because it may possess:

* a creator;
* ownership;
* damage;
* provenance;
* history;
* relationships;
* independent lifecycle.

---

# When a Concept Must Become an Entity

A concept SHOULD be modeled as an Entity when one or more of the following are required:

* stable identity;
* independent lifecycle;
* mutable state;
* ownership;
* containment;
* relationships;
* historical attribution;
* event participation;
* provenance;
* permissions;
* behavior through capabilities;
* reference by other entities;
* persistence across time.

A concept SHOULD remain a Value when:

* equality depends only on attributes;
* it has no independent lifecycle;
* it is never referenced independently;
* history is irrelevant;
* replacement by an equivalent value has no domain consequence.

---

# Entity Composition

Entities are composed from explicit parts.

Nexus prefers composition over inheritance.

Conceptually:

```text
Entity
├── Identity
├── Properties
├── Components
├── Capabilities
├── Relationships
├── Lifecycle
└── Metadata
```

These are conceptual categories.

They do not require a single physical data structure.

---

# Properties

Properties describe current characteristics of an Entity.

Examples include:

* name;
* mass;
* material;
* durability;
* temperature;
* health;
* age;
* capacity;
* condition;
* quality.

Properties are state.

Properties MUST NOT define hidden behavior.

Example:

```text
Durability: 72
Material: Iron
Mass: 4.8 kg
```

These values describe an Entity.

They do not determine by themselves how actions are processed.

Domain rules interpret them.

---

# Components

A Component is a cohesive set of state describing one aspect of an Entity.

Examples include:

* SpatialPresence;
* Inventory;
* Durability;
* Ownership;
* BiologicalState;
* ProductionState;
* Membership;
* Knowledge;
* Reputation;
* Communication;
* Container;
* EnergyStorage.

Components SHOULD group state that evolves together.

A Component MUST have clear semantic meaning.

A Component MUST NOT become a generic container for unrelated fields.

Components MUST contain state, not arbitrary hidden behavior.

---

# Nexus Is Not a Traditional ECS

Nexus may use implementation techniques inspired by Entity Component Systems.

However, its conceptual Entity System is not defined by:

* contiguous component storage;
* archetypes;
* frame iteration;
* cache-oriented memory layout;
* per-frame systems;
* rendering synchronization.

Traditional ECS designs frequently optimize real-time simulation and rendering.

Nexus optimizes for:

* stable identity;
* persistence;
* history;
* event-driven change;
* semantic composition;
* world evolution over long periods.

An implementation MAY use an ECS internally.

The conceptual model MUST remain independent from that choice.

---

# Capabilities

A Capability describes what kinds of actions an Entity may participate in.

Examples include:

* Movable;
* Traversable;
* Harvestable;
* Container;
* CraftingStation;
* Communicative;
* TradeParticipant;
* Buildable;
* Repairable;
* Combustible;
* Governable;
* Ownable.

Capabilities do not guarantee that an action will succeed.

They indicate that the Entity may participate in the corresponding domain process.

For example:

```text
Tree
├── Harvestable
├── Combustible
└── SpatialPresence
```

A tree being Harvestable does not mean every actor may harvest it.

Validation may still consider:

* tools;
* distance;
* permission;
* protection;
* current condition;
* local rules;
* environmental constraints.

---

# Capability Versus Component

A Component stores state.

A Capability declares semantic participation.

They may be related but MUST remain conceptually distinct.

Example:

```text
Container Component:
- capacity
- current contents
- weight limit

Container Capability:
- may contain entities
- supports InsertItem
- supports RemoveItem
```

A Capability MAY be derived from the presence and configuration of Components.

The runtime MUST avoid storing contradictory capability and component information.

---

# Actions Do Not Belong to Entities

Entities do not own executable domain methods.

The following conceptual pattern is discouraged:

```text
tree.cut()
player.move()
market.trade()
bridge.repair()
```

This pattern hides validation, context, event production, and world rules inside objects.

Nexus uses the EARST Execution Model:

```text
Entity
    participates in
Action
    evaluated by
Domain Rules
    producing
Event
    applied to
State
```

Entities participate in actions.

They do not directly mutate themselves or other entities.

---

# Entity Types

An Entity Type is a reusable description of expected composition and semantics.

Examples include:

* Human;
* Tree;
* Building;
* Vehicle;
* Organization;
* Contract;
* Market;
* River;
* Tool.

Entity Types MAY define:

* default components;
* default properties;
* available capabilities;
* validation constraints;
* schema expectations;
* migration rules.

Entity Types MUST NOT create rigid inheritance hierarchies.

Entity Types are templates for composition.

They are not permanent class assignments.

---

# Dynamic Composition

An Entity MAY gain or lose Components and Capabilities over time.

Examples:

* a container is damaged and loses its Sealed capability;
* a settlement gains Governance;
* a character learns Communication in a language;
* a building gains EnergyProduction;
* a vehicle loses Mobility after damage;
* a group becomes a recognized Organization.

Composition changes MUST occur through events.

Example:

```text
CapabilityGranted
ComponentAttached
ComponentRemoved
EntityReclassified
```

The runtime MUST preserve historical meaning when composition changes.

---

# Entity Classification

Classification helps systems and observers understand an Entity.

Classification MAY include:

* type;
* categories;
* tags;
* roles;
* ontological relationships.

Classification MUST NOT replace capabilities.

A label such as `Tree` is descriptive.

The capability `Harvestable` determines participation in harvesting actions.

Systems SHOULD validate capabilities and state rather than relying only on broad labels.

---

# Tags

Tags provide lightweight classification.

Examples:

* organic;
* flammable;
* public;
* sacred;
* restricted;
* perishable;
* historical;
* portable.

Tags MAY assist:

* querying;
* rule selection;
* projections;
* discovery;
* client representation.

Tags MUST NOT become a substitute for explicit state or rules.

A tag MUST NOT silently introduce behavior that cannot be understood from the domain model.

---

# Relationships

Entities participate in explicit relationships.

Examples include:

```text
owns
created
contains
member_of
located_in
controls
owes
trusts
allied_with
hostile_toward
contributed_to
parent_of
supplies
governs
```

Relationships are part of authoritative World State.

They MUST NOT exist only as duplicated fields on unrelated entities.

---

# Relationship Direction

Relationships MUST define direction when direction is meaningful.

Example:

```text
Paulo owns Sword
```

is not semantically identical to:

```text
Sword owns Paulo
```

Inverse relationships MAY be derived.

The runtime SHOULD avoid storing both directions as independent mutable facts unless consistency is explicitly maintained.

---

# Relationship Cardinality

Relationships SHOULD define expected cardinality where relevant.

Examples:

* one item has at most one exclusive current owner;
* one entity may belong to multiple organizations;
* one room may contain many entities;
* one contract may have multiple parties;
* one building may have multiple contributors.

Cardinality constraints MUST be validated by domain rules.

---

# Relationship State

A relationship may possess its own state.

Example:

```text
Employment Relationship
├── start time
├── compensation
├── permissions
├── status
└── history
```

When a relationship has independent lifecycle, attributes, permissions, or history, it SHOULD be modeled as an Entity.

This avoids overloading simple edges with complex behavior.

---

# Containment

Containment is a specialized relationship.

Examples include:

* item inside container;
* player inside room;
* room inside building;
* cargo inside vehicle;
* organization inside federation.

Containment MUST be explicit.

Containment MUST prevent invalid cycles unless the domain explicitly supports them.

Example of an invalid cycle:

```text
Box A contains Box B
Box B contains Box A
```

The runtime MUST define containment semantics for:

* capacity;
* visibility;
* traversal;
* ownership;
* access;
* weight;
* nested queries;
* lifecycle.

---

# Ownership

Ownership is a relationship, not a field of intrinsic identity.

Ownership MAY change without replacing the owned Entity.

Ownership MUST be explicit and historically attributable.

An Entity MAY have:

* one exclusive owner;
* multiple shared owners;
* institutional ownership;
* no owner;
* disputed ownership;
* temporary custodianship.

The World Model and application rules determine valid ownership forms.

Ownership MUST NOT automatically imply:

* physical possession;
* location;
* access;
* authorship;
* control.

These concepts require separate relationships or permissions.

---

# Authorship

Authorship identifies who created or substantially originated an Entity.

Authorship differs from ownership.

Example:

```text
Paulo created Sword
Ana currently owns Sword
Carlos currently carries Sword
```

All three facts may be simultaneously valid.

Authorship SHOULD be preserved when meaningful.

It supports:

* provenance;
* reputation;
* historical attribution;
* item identity;
* world memory.

---

# Provenance

Provenance describes how an Entity came into existence and how it changed.

Provenance MAY include:

* creator;
* contributors;
* source entities;
* source materials;
* creation location;
* creation time;
* transformation events;
* previous owners;
* repair history;
* migration history.

Provenance MUST derive from authoritative events.

It MUST NOT depend on client-generated descriptive text.

---

# Aggregates

Some actions require consistency across multiple Entities.

An Aggregate is a domain consistency boundary.

It defines which state must be evaluated together when validating an action.

Examples:

* a trade involving two players and exchanged items;
* transferring an item between containers;
* completing a construction project;
* assigning membership in an organization;
* modifying exclusive ownership.

Aggregates are not permanent object hierarchies.

They are consistency boundaries for specific domain operations.

The runtime SHOULD keep aggregates as small as correctness permits.

---

# Aggregate Root

An Aggregate MAY define a primary identity used to coordinate its invariants.

Example:

```text
Trade Agreement
├── Party A
├── Party B
├── Offered Assets
├── Requested Assets
└── Status
```

The Trade Agreement may act as the Aggregate Root.

This does not grant it universal control over the participating Entities.

It only defines the consistency context of that transaction.

---

# Entity Lifecycle

Every Entity has a lifecycle.

A generic lifecycle may include:

```text
Planned
    ↓
Created
    ↓
Active
    ↓
Inactive
    ↓
Terminated
    ↓
Archived
```

Applications MAY define additional lifecycle states.

Lifecycle changes MUST be explicit.

Lifecycle changes MUST occur through events.

---

# Entity Creation

Entity creation establishes:

* stable identity;
* initial type or classification;
* initial components;
* initial capabilities;
* initial relationships;
* initial lifecycle state;
* creation time;
* provenance origin.

Entity creation MUST produce an event.

Example:

```text
EntityCreated
```

Domain-specific creation events MAY provide stronger semantics:

```text
TreePlanted
BuildingFounded
OrganizationEstablished
ItemCrafted
```

A domain-specific event MAY also imply Entity creation.

---

# Entity Activation

An Entity MAY exist before becoming active.

Examples:

* a planned building;
* a pending contract;
* an unborn organism;
* a scheduled institution;
* an incomplete vehicle.

Activation MUST be explicit when inactive Entities participate differently in rules.

---

# Entity Transformation

An Entity may change substantially without losing identity.

Examples:

* raw structure becomes completed building;
* village becomes city;
* damaged item becomes repaired item;
* organization changes government form;
* juvenile organism becomes adult.

Transformation MUST preserve identity when the domain considers continuity more important than replacement.

Transformation MUST create a new Entity when continuity is not valid.

This decision is domain-specific and MUST be explicit.

---

# Entity Termination

Termination means an Entity no longer participates normally in current reality.

Termination MAY represent:

* destruction;
* death;
* dissolution;
* expiration;
* decommissioning;
* consumption;
* completion;
* cancellation.

Terminated Entities SHOULD remain historically referenceable.

Termination MUST NOT erase history.

---

# Deletion

Authoritative Entities SHOULD rarely be physically deleted.

Physical deletion destroys:

* historical attribution;
* references;
* provenance;
* causality;
* auditability.

The runtime SHOULD prefer lifecycle termination and archival.

Physical deletion MAY be permitted for:

* invalid test data;
* privacy requirements;
* administrative correction under controlled procedures;
* entities never committed to authoritative history.

Deletion policies are further defined in persistence and security documentation.

---

# Tombstones

A Tombstone is a minimal record preserving the prior existence of a removed or unavailable Entity.

A Tombstone MAY preserve:

* identifier;
* entity type;
* creation time;
* termination time;
* deletion reason;
* reference metadata.

Tombstones help maintain historical consistency when full data cannot remain available.

---

# Entity Version

Entity state evolves through events.

A materialized Entity SHOULD expose a version or revision.

The version represents how many authoritative changes have been applied or another equivalent monotonic revision.

Entity versions enable:

* optimistic concurrency;
* stale action detection;
* deterministic replay;
* cache invalidation;
* projection synchronization.

A version MUST NOT be treated as World Time.

Multiple Entities may have different versions at the same point in World Time.

---

# Entity References

Systems and events SHOULD reference Entities using stable identifiers.

References MUST NOT rely solely on:

* names;
* array indexes;
* coordinates;
* current owners;
* client session identifiers;
* transient database row positions.

A reference MAY include an expected Entity version when concurrency validation is required.

---

# Missing References

The runtime MUST define behavior for references to unavailable Entities.

An Entity may be:

* unknown;
* not yet loaded;
* terminated;
* archived;
* deleted;
* outside observer permissions;
* in another World.

These conditions are not equivalent.

The runtime MUST NOT collapse them into a single ambiguous `not found` domain state.

External protocols may expose limited information for security reasons.

Authoritative domain handling must remain precise.

---

# Entity Snapshots

A snapshot is a materialized representation of Entity state at a specific revision.

Snapshots MAY be used for:

* persistence;
* loading;
* projections;
* caching;
* debugging;
* replay acceleration.

Snapshots are not events.

Snapshots do not replace history.

Snapshots MUST identify:

* Entity;
* revision;
* World context;
* snapshot time;
* schema or rule version where relevant.

---

# Entity Schemas

Entity composition requires explicit schema definitions.

Schemas MAY define:

* required components;
* optional components;
* allowed capabilities;
* property types;
* validation constraints;
* migration rules;
* compatibility expectations.

Schemas MUST be versioned when changes affect persisted state or deterministic replay.

Schemas SHOULD allow evolution without requiring every historical Entity to be immediately rewritten.

---

# Schema Evolution

Entity schemas will change.

Schema evolution MUST account for:

* existing persisted Entities;
* historical events;
* snapshots;
* client projections;
* rule compatibility;
* deterministic reconstruction.

Schema changes MUST NOT silently alter the historical meaning of existing data.

Migrations MUST be explicit.

---

# Entity Invariants

An invariant is a condition that MUST remain true.

Examples:

* an exclusive item has at most one current owner;
* an Entity cannot contain itself;
* a terminated contract cannot become active without a valid restoration event;
* inventory weight cannot exceed capacity unless the domain supports overload;
* a building cannot be both completed and under initial construction.

Invariants MUST be validated within the relevant consistency boundary.

An event MUST NOT be accepted if applying it would violate an invariant.

---

# State Mutation

Entity state changes only through events.

Conceptually:

```text
Current Entity State
        +
Domain Event
        =
New Entity State
```

Reducers or equivalent state transition functions MUST be deterministic.

State mutation functions MUST NOT:

* access external services;
* use hidden randomness;
* depend on client state;
* produce unrelated side effects;
* modify unrelated Worlds.

---

# Behavior and Domain Services

Some behavior does not belong to a single Entity.

Examples:

* calculating a trade;
* validating movement between boundaries;
* resolving construction contributions;
* applying environmental effects;
* determining resource transformation.

This behavior belongs to domain rules or domain services.

Domain services:

* read relevant authoritative state;
* validate actions;
* produce events;
* do not mutate state directly.

---

# Automated Entities

Entities controlled by artificial intelligence or automation follow the same Entity System.

They MUST NOT receive privileged access to World State changes.

An automated actor:

* observes permitted projections;
* selects an action;
* submits the action;
* receives the resulting events.

The runtime evaluates the action exactly as it would for any other authorized actor.

---

# Collective Entities

Organizations, settlements, institutions, and markets may be Entities.

A Collective Entity may possess:

* membership;
* treasury;
* reputation;
* property;
* governance;
* rules;
* authority;
* relationships;
* lifecycle.

Collective Entities do not require human-like intelligence.

They require stable identity and world participation.

---

# Environmental Entities

Environmental systems may also be represented as Entities when stable identity is useful.

Examples:

* a storm;
* a wildfire;
* a disease outbreak;
* a river;
* a weather front;
* a migrating animal group.

An environmental process SHOULD become an Entity when it possesses:

* location;
* lifecycle;
* state;
* relationships;
* causal history;
* capacity to participate in actions or events.

Simple environmental values do not need Entity identity.

---

# Ephemeral Entities

Some Entities may have very short lifecycles.

Examples:

* a temporary trade offer;
* a projectile in a specialized simulation;
* a short-lived fire;
* a transient communication channel;
* a temporary legal order.

Short lifespan does not eliminate the need for identity when the Entity participates in authoritative reality.

However, implementations SHOULD avoid unnecessary Entity creation for values that do not require independent history or references.

---

# Entity Discovery

An Entity may exist without being known to an observer.

Discovery changes observer knowledge.

It does not create the Entity.

Discovery MAY produce events such as:

```text
EntityDiscovered
IdentityRecognized
LocationLearned
PropertyRevealed
```

Observer-specific knowledge is distinct from authoritative Entity State.

---

# Entity Projections

A projection is a read model derived from Entity State and observer context.

Different observers may receive different projections of the same Entity.

Example:

```text
Authoritative Entity:
entity_42

Observer A sees:
Paulo, trusted blacksmith

Observer B sees:
Unknown traveler

Administrative observer sees:
Complete authoritative state
```

Projections MUST NOT become authoritative merely because clients use them.

---

# Privacy and Visibility

Entity existence does not imply universal visibility.

Visibility MAY depend on:

* observer permissions;
* spatial relationship;
* knowledge;
* concealment;
* social relationships;
* legal restrictions;
* application-specific perception rules.

Hidden state MUST remain explicit in authoritative reality.

Clients MUST NOT be trusted to hide sensitive Entity data they should never have received.

---

# Entity Commands and Actions

Actions SHOULD identify:

* initiating Entity;
* target Entities;
* intended operation;
* relevant parameters;
* expected versions where necessary;
* World context;
* authorization context;
* correlation identifier.

Example:

```text
Action: TransferEntity

Actor:
player_123

Entity:
item_456

From:
container_789

To:
container_321
```

The action remains an intention.

Only resulting events are facts.

---

# Entity Events

Entity-related events SHOULD identify:

* affected Entity or Entities;
* actor where relevant;
* event type;
* World Time;
* causal context;
* correlation;
* prior revision where required;
* resulting revision where required.

Examples:

```text
EntityCreated
ComponentAttached
CapabilityGranted
OwnershipTransferred
EntityMoved
EntityDamaged
EntityRepaired
EntityTransformed
EntityTerminated
```

Domain-specific events are preferred when they preserve stronger meaning.

Example:

```text
SwordForged
```

is often more meaningful than:

```text
EntityCreated
```

The system MAY emit both a domain event and a generalized integration projection when needed.

---

# Entity Consistency Across Processes

Implementation may distribute Entity processing across multiple processes or hosts.

Distribution MUST NOT change domain semantics.

The runtime MUST preserve:

* stable identity;
* event ordering where required;
* invariant enforcement;
* authoritative ownership of mutation;
* deterministic transitions;
* causal traceability.

An Entity MUST NOT become two independently authoritative realities because of infrastructure partitioning.

Distributed consistency strategies are defined by later architectural decisions.

---

# Locality

Entities frequently interact with nearby or related Entities.

The runtime MAY use locality to optimize:

* loading;
* routing;
* caching;
* event delivery;
* consistency boundaries.

Locality MAY be:

* spatial;
* organizational;
* economic;
* causal;
* ownership-based;
* domain-defined.

Optimization through locality MUST NOT alter authoritative semantics.

---

# Entity Partitioning

Entity partitioning is an infrastructure concern.

The conceptual Entity System MUST NOT assume:

* one Entity per process;
* one boundary per server;
* one World per database;
* all Entities loaded simultaneously.

Partitioning decisions MUST preserve World consistency and EARST execution.

---

# Entity Registry

A Nexus implementation will commonly require an authoritative registry capable of resolving Entity identity.

The registry MAY provide:

* identity existence;
* lifecycle status;
* type or schema information;
* current location or partition;
* revision metadata;
* loading information.

The Entity Registry MUST NOT become a God Object containing all Entity behavior.

It resolves identity.

It does not own every domain rule.

---

# Determinism

Entity transitions MUST be deterministic when replay is required.

Given:

* the same prior Entity State;
* the same event;
* the same schema version;
* the same rule version;

the resulting Entity State SHOULD be identical.

External information used during validation MUST be captured in the produced event when required for later reconstruction.

---

# Example: A Forged Tool

Initial values:

```text
Iron Ingot
Wooden Handle
```

Action:

```text
ForgeTool
```

Validation considers:

* actor knowledge;
* available materials;
* crafting station;
* tool condition;
* World rules;
* environment.

Accepted events may include:

```text
MaterialsConsumed
ToolForged
EntityCreated
AuthorshipEstablished
ItemPlacedInContainer
```

The resulting tool is an Entity because it possesses:

* stable identity;
* creator;
* material provenance;
* quality;
* durability;
* ownership;
* location;
* lifecycle;
* history.

The material quantities may have been Values or Entities depending on provenance requirements.

---

# Example: Settlement Evolution

Initial Entity:

```text
Settlement
├── Population
├── BoundaryAssociation
├── ResourceStorage
└── InformalGovernance
```

As the settlement changes, events may produce:

```text
PopulationThresholdReached
GovernanceEstablished
MarketFounded
SettlementReclassified
```

The Entity remains the same settlement.

Its composition and classification change.

A new identity is unnecessary unless the domain defines the new institution as a separate Entity.

---

# Example: Organization Membership

Entities:

```text
Player
Organization
Membership Agreement
```

The Membership Agreement is modeled as an Entity because it contains:

* start time;
* role;
* permissions;
* status;
* obligations;
* history.

Events:

```text
MembershipRequested
MembershipApproved
MembershipRoleChanged
MembershipTerminated
```

The relationship has enough lifecycle and state to justify independent identity.

---

# Example: Destroyed Building

A building is destroyed.

The runtime produces:

```text
BuildingDestroyed
EntityTerminated
TraversalConnectionRemoved
OwnershipRelationshipEnded
```

The building is no longer active.

Its Entity identity remains historically referenceable.

The World can still answer:

* who built it;
* who owned it;
* when it was destroyed;
* what caused its destruction;
* which materials originated from it.

---

# Normative Requirements

An Entity:

* MUST have stable identity;
* MUST belong to exactly one World context;
* MUST change only through events;
* MUST have explicit lifecycle state;
* MUST preserve historical references after termination when required;
* MUST NOT contain hidden domain behavior;
* MUST NOT mutate itself or other Entities directly;
* MUST NOT derive identity from mutable properties;
* MUST expose composition explicitly;
* MUST preserve invariants through authoritative validation.

The Entity System:

* MUST distinguish Entities from Values;
* MUST distinguish identity from type;
* MUST distinguish Components from Capabilities;
* MUST represent meaningful relationships explicitly;
* MUST support dynamic composition;
* MUST support schema evolution;
* MUST remain independent of rendering;
* MUST remain independent of deployment topology;
* MUST integrate with the EARST Execution Model.

The Entity System SHOULD:

* preserve provenance;
* preserve authorship where meaningful;
* retain terminated identities;
* support observer-specific projections;
* keep aggregates small;
* favor domain-specific events;
* support optimistic concurrency through revisions;
* model complex relationships as Entities.

The Entity System MAY:

* use ECS techniques internally;
* support procedural Entity creation;
* represent environmental systems as Entities;
* distribute Entities across infrastructure partitions;
* support temporary or ephemeral Entities.

---

# Anti-Patterns

## Inheritance-Based Domain Hierarchies

Example:

```text
Entity
└── LivingEntity
    └── Human
        └── Player
            └── BlacksmithPlayer
```

Why it fails:

* behavior becomes rigid;
* composition becomes difficult;
* identities cannot evolve naturally;
* shared capabilities require duplication;
* application assumptions enter the runtime.

---

## Entity as Mutable Object

Example:

```text
player.transfer(item, target)
```

Why it fails:

* validation becomes hidden;
* events may be bypassed;
* cross-entity invariants become unclear;
* replay becomes difficult.

---

## Treating Every Value as an Entity

Treating every number, material quantity, status, or temporary calculation as an Entity.

Why it fails:

* identity loses meaning;
* event volume increases without value;
* lifecycle management becomes unnecessary overhead.

Law III states that everything that exists independently within World Reality is an Entity.

It does not require every value to become one.

---

## Entity Type as Behavior

Assuming a broad type automatically defines all behavior.

Why it fails:

* capabilities become implicit;
* special cases multiply;
* dynamic evolution becomes difficult.

---

## Ownership as Containment

Assuming the owner of an Entity physically contains it.

Why it fails:

Ownership, possession, location, and control are different relationships.

---

## Deletion as Lifecycle

Physically deleting Entities whenever they become inactive.

Why it fails:

* history breaks;
* references break;
* reputation loses attribution;
* provenance disappears.

---

## Client-Generated Identity

Allowing clients to declare authoritative Entity identifiers without controlled validation.

Why it fails:

* collisions;
* spoofing;
* unauthorized references;
* inconsistent World identity.

---

## Hidden Component Behavior

Allowing Components to execute side effects or mutate unrelated state.

Why it fails:

Components stop being explicit state and become concealed systems.

---

## Unbounded Aggregates

Loading or locking entire regions of the World for routine actions.

Why it fails:

* contention increases;
* scalability decreases;
* domain boundaries become unclear.

---

## Duplicate Relationships

Storing independently mutable relationship facts on both sides.

Example:

```text
Player.owner_of = Sword
Sword.owner = Player
```

Why it fails:

The two facts can diverge.

A single authoritative relationship should define the truth.

---

# Architectural Consequences

## Identity Survives Change

Entities may evolve dramatically while retaining historical continuity.

---

## Behavior Remains External

Domain rules remain visible, testable, and compatible with EARST.

---

## Worlds Become Extensible

New entity kinds emerge through composition rather than runtime inheritance changes.

---

## History Remains Attributable

Authorship, ownership, transformation, and destruction remain connected to stable identities.

---

## Clients Remain Independent

Clients render projections without owning Entity semantics.

---

## Persistence Becomes Predictable

Entity state, revisions, snapshots, and lifecycle are explicit.

---

## Distributed Execution Remains Possible

Infrastructure may partition Entities without changing the conceptual model.

---

# Design Checklist

Before introducing a new Entity concept, answer:

1. Does this concept require independent identity?

2. Would two instances with identical attributes still be meaningfully different?

3. Does it possess an independent lifecycle?

4. Does it require history, provenance, ownership, or relationships?

5. Could it remain a Value instead?

6. Which Components describe its state?

7. Which Capabilities permit participation in actions?

8. Which invariants must remain true?

9. Which events create, modify, transform, or terminate it?

10. Which relationships connect it to other Entities?

11. How is it represented when no observers are connected?

12. How does its schema evolve?

13. Does it preserve the Twelve Laws of Nexus?

---

# Relationship with EARST

EARST means Entity, Action, Resolution, State, and Time (`adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md`).

Event is not a separate EARST letter. Accepted Events are produced by Resolution and materialized into State through Reducers.

The Entity System provides the `Entity` dimension of the EARST Execution Model.

```text
Entity
    identifies participants

Action
    requests interaction involving Entities

Resolution
    evaluates authorization and domain validity

Event
    records what happened to or between Entities

State
    represents current Entity composition and relationships

Time
    orders Entity lifecycle and transformation
```

Entities do not bypass EARST.

Every authoritative Entity change follows the World Loop.

---

# Relationship with Other Documents

This document depends on:

* `000_PHILOSOPHY.md`
* `002_VISION.md`
* `003_PRINCIPLES.md`
* `004_NEXUS_ARCHITECTURE.md`
* `adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md`
* `005_WORLD_MODEL.md`

This document establishes the foundation for:

* `007_PLAYER_MODEL.md`
* `008_REPUTATION.md`
* `009_SKILLS.md`
* `010_CRAFTING.md`
* `011_ECONOMY.md`
* `012_EVENTS.md`
* `014_PERSISTENCE.md`
* `015_AI.md`
* `017_SECURITY.md`

---

# Final Statement

An Entity is not a class.

It is not a mutable object.

It is not a rendering primitive.

An Entity is a stable identity participating in a persistent World.

Its current form is composition.

Its changes are events.

Its continuity is history.

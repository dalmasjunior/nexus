# Nexus World Model

> **"Reality does not require observers to exist."**

---

* Project: Nexus
* Document: 005_WORLD_MODEL
* Status: Draft
* Version: 1.1
* Last Updated: 2026-07-14

---

# Abstract

This document defines the conceptual world model of the Nexus Runtime.

The runtime does not model a world as a map, scene, level, shard, or collection of player-accessible areas.

A Nexus world is a bounded persistent reality composed of connected spatial boundaries, entities, rules, relationships, state, time, and history.

The world exists independently of:

* players;
* clients;
* observers;
* rendering systems;
* applications;
* network connections.

Clients may render the same world as text, two-dimensional graphics, three-dimensional environments, diagrams, maps, or other representations.

These representations are not part of the world model.

The runtime owns reality.

Clients own representation.

---

# Scope

This document defines:

* reality as the highest conceptual abstraction;
* the distinction between reality, world, state, and representation;
* the world as a bounded simulation context;
* spatial boundaries and their topology;
* containment and relationships;
* world rules;
* world independence from observers;
* the interaction between the World Model and the EARST Execution Model.

This document does not define:

* entity implementation details;
* player-specific behavior;
* event persistence mechanisms;
* transport protocols;
* graphical coordinate systems;
* database schemas;
* server deployment topology.

Those concerns are addressed in later documents.

---

# Reality

Reality is the highest conceptual abstraction inside Nexus.

Reality is everything the runtime considers true at a particular point in world time.

It includes:

* which entities exist;
* where entities are located;
* how entities relate to each other;
* which rules are active;
* which scheduled consequences are pending;
* what has happened;
* what conditions currently hold.

Reality does not depend on being observed.

A player disconnecting does not suspend reality.

A client crashing does not suspend reality.

The absence of connected clients does not suspend reality.

The runtime MUST treat observers as participants in reality, not as prerequisites for its existence.

---

# The Observer Principle

The Observer Principle states:

> Reality does not require observers to exist.

An observer is any external system that receives or interprets information about the world.

Observers may include:

* human-facing clients;
* terminal applications;
* graphical clients;
* monitoring systems;
* analytics consumers;
* replay tools;
* artificial intelligence agents;
* administrative interfaces;
* external integrations.

Observers MAY request actions when authorized.

Observers MAY receive events and state projections.

Observers MUST NOT define reality.

The world MUST continue evolving when no observers are connected.

No world rule may depend solely on whether a graphical client, player session, or monitoring process is currently observing a location.

---

# The World

A World is the bounded, persistent reality managed by Nexus.

Formally:

> A World is a persistent simulation boundary containing entities, spatial topology, relationships, active rules, world state, time, and history.

A World answers the following questions:

* What exists?
* Where does it exist?
* What is connected?
* What contains what?
* Which rules apply?
* What is currently true?
* What happened previously?
* What may happen next?

A World is not merely a container object.

It is the complete domain boundary within which facts have meaning.

An entity identifier is meaningful within a World.

An event modifies a World.

A rule applies within a World.

A timestamp refers to a World timeline.

---

# A World Is Not a Map

A map is a representation.

A World is reality.

The runtime MUST NOT require a visual map to represent spatial structure.

A client may render the same World as:

* a text-based room graph;
* a two-dimensional tile map;
* an isometric city;
* a three-dimensional landscape;
* a network diagram;
* a list of connected locations;
* an accessibility-oriented audio interface.

None of those representations change the underlying World.

The runtime therefore models topology and spatial semantics rather than presentation.

---

# World Boundary

Every World has a boundary.

The World boundary defines the limit within which:

* identities are unique;
* events are ordered;
* rules are consistent;
* state is authoritative;
* world time is meaningful;
* history can be reconstructed.

Anything outside that boundary is external to the World.

External systems may interact with the World through explicit interfaces, but MUST NOT mutate it directly.

A World boundary is conceptual.

It does not necessarily correspond to:

* one operating system process;
* one physical server;
* one database;
* one region;
* one network endpoint.

Infrastructure may change without changing the World boundary.

---

# World Identity

Every World MUST have a stable identity.

World identity MUST remain stable across:

* process restarts;
* deployments;
* snapshot restoration;
* infrastructure migrations;
* client reconnections.

A World identity MUST NOT be derived from temporary runtime information such as:

* process identifiers;
* hostnames;
* ports;
* memory addresses;
* deployment names.

World identity provides context for every entity, event, scheduled operation, and state projection associated with that World.

---

# World State

World State is the currently materialized truth of a World.

It contains the present consequences of all accepted events up to a specific point in World Time.

Conceptually:

```text
Initial World State
        +
Ordered Domain Events
        =
Current World State
```

World State is mutable only through event application.

No subsystem may modify World State directly.

World State SHOULD be treated as a materialized representation of history rather than as the sole source of truth.

The persistence strategy may vary, but the conceptual distinction MUST remain:

* events describe what happened;
* state describes what is currently true.

---

# World History

World History is the ordered sequence of facts that produced the current World State.

History enables:

* auditing;
* replay;
* debugging;
* reconstruction;
* historical queries;
* reputation derivation;
* narrative generation;
* artificial intelligence context;
* analysis of long-term world evolution.

History is not decorative metadata.

It is part of the World Model.

A persistent world without history can remember state but cannot explain how that state emerged.

Nexus SHOULD preserve enough historical information to answer meaningful causal questions.

Examples:

* Who built this bridge?
* Why is this settlement abandoned?
* Which event caused the market shortage?
* Who contributed to this structure?
* When did this road become inaccessible?
* Which sequence of events created this conflict?

---

# World Time

Every World has a logical timeline called World Time.

World Time is distinct from infrastructure time.

The World Model MUST NOT assume that one second of Wall Clock time always equals one second of World Time.

Applications MAY define:

* real-time worlds;
* accelerated worlds;
* paused administrative states;
* scheduled maintenance intervals;
* historical simulations;
* deterministic test timelines.

World Time provides temporal meaning to:

* events;
* entity lifecycles;
* growth;
* decay;
* travel;
* production;
* weather;
* resource regeneration;
* scheduled consequences.

Time is covered in greater architectural detail by the runtime and event documents.

---

# World Composition

A World is conceptually composed of the following elements:

```text
World
├── Identity
├── Time
├── Spatial Topology
├── Entities
├── Relationships
├── Rules
├── State
├── Scheduled Consequences
└── History
```

These elements are conceptual responsibilities.

They do not imply specific modules, classes, database tables, or packages.

---

# Spatial Topology

Spatial Topology describes how locations and spatial boundaries relate to each other.

Nexus MUST model space independently from rendering.

The base spatial model is a graph.

```text
Boundary
    │
    ├── Connection
    │       └── Boundary
    │
    ├── Contains
    │       └── Entity
    │
    └── Contained By
            └── Boundary
```

Graph nodes represent spatial boundaries.

Graph edges represent spatial relationships.

This allows the same model to represent:

* rooms;
* buildings;
* roads;
* villages;
* forests;
* caves;
* planets;
* ships;
* economic regions;
* communication networks;
* abstract social spaces.

---

# Spatial Boundary

A Spatial Boundary is a region of reality with defined containment and traversal semantics.

Examples include:

* a room;
* a field;
* a house;
* a district;
* a forest;
* a vessel;
* a planet;
* a market region;
* an administrative territory.

A Spatial Boundary MAY contain:

* entities;
* other boundaries;
* connections;
* local rules;
* environmental state;
* resources;
* scheduled processes.

A Spatial Boundary does not require geometric coordinates.

Coordinates MAY be added by applications or specialized spatial systems.

The conceptual model requires only that containment and relationships are explicit.

---

# Nested Boundaries

Boundaries MAY contain other boundaries.

Example:

```text
World
└── Continent
    └── Region
        └── City
            └── District
                └── Building
                    └── Room
```

Nesting allows the runtime to represent scale without forcing every system to process the entire World.

Rules MAY be inherited, overridden, or composed across boundary levels, provided precedence is explicit and deterministic.

Boundary nesting MUST NOT create ambiguous containment.

An entity MUST have a determinable spatial context at any point in World Time.

---

# Boundary Connections

Boundaries are connected through explicit relationships.

Connections may represent:

* physical traversal;
* visibility;
* communication;
* trade;
* influence;
* transportation;
* containment transitions;
* portals;
* logical adjacency.

A connection MUST describe its semantics.

The runtime MUST NOT assume that every connection means unrestricted two-way movement.

A connection may be:

* directed;
* bidirectional;
* conditional;
* temporary;
* scheduled;
* capacity-limited;
* hidden;
* discoverable;
* blocked;
* owned;
* controlled.

Example:

```text
Northern Village
    │
    ├── RoadTo
    │       └── Southern Forest
    │
    └── RiverRouteTo
            └── Coastal Market
```

---

# Spatial Relationships

Nexus MUST distinguish spatial relationships from visual coordinates.

Examples of spatial relationships include:

* inside;
* adjacent to;
* connected to;
* above;
* below;
* reachable from;
* visible from;
* controlled by;
* supplied by;
* isolated from.

Applications MAY introduce geometry, but geometry MUST NOT replace semantic relationships.

A three-dimensional client may need coordinates.

A terminal client may not.

Both MUST observe the same spatial reality.

---

# Movement

Movement is not direct coordinate mutation.

Movement is an action evaluated against spatial topology and world rules.

Conceptually:

```text
Entity
    │
    ▼
Move Action
    │
    ▼
Traversal Validation
    │
    ▼
EntityMoved Event
    │
    ▼
Updated Spatial Relationship
```

Movement validation may consider:

* source boundary;
* destination boundary;
* available connection;
* connection direction;
* traversal requirements;
* capacity;
* permissions;
* entity capabilities;
* environmental conditions;
* scheduled restrictions;
* travel duration.

The World Model defines where movement is possible.

The EARST Model defines how movement becomes reality.

---

# Entities in the World

Everything that exists within a World and requires independent identity is represented as an Entity.

Examples include:

* players;
* animals;
* plants;
* items;
* buildings;
* organizations;
* vehicles;
* settlements;
* weather systems;
* contracts;
* institutions.

The World MUST NOT maintain privileged collections such as:

```text
world.players
world.npcs
world.buildings
```

Instead, the World contains entities whose capabilities and properties determine how they participate in reality.

The Entity System is defined in `006_ENTITY_SYSTEM.md`.

---

# Entity Containment

Entities exist within explicit contexts.

An entity may be:

* located in a boundary;
* contained by another entity;
* associated with an organization;
* attached to a structure;
* transported by another entity;
* temporarily unlocated during controlled transitions.

Containment MUST be represented explicitly.

Examples:

```text
Sword
└── contained_by
    └── Backpack
        └── carried_by
            └── Player
```

```text
Passenger
└── located_in
    └── Ship
        └── located_in
            └── Harbor
```

Containment relationships MUST NOT be inferred only from client presentation.

---

# Relationships

Relationships are first-class elements of the World Model.

A relationship connects two or more identities with explicit meaning.

Examples include:

* owns;
* created;
* located in;
* member of;
* owes;
* trusts;
* supplies;
* controls;
* contributed to;
* parent of;
* allied with;
* hostile toward.

Relationships allow the World to represent more than physical presence.

They enable:

* social structures;
* economic dependencies;
* political systems;
* historical attribution;
* ownership;
* reputation;
* authority;
* collaboration.

Relationships MAY have their own identity when they possess:

* lifecycle;
* state;
* history;
* permissions;
* attributes;
* events.

For example, a trade agreement may be modeled as an entity rather than as a simple edge.

---

# World Rules

World Rules define what reality permits.

Rules are not content.

Rules are constraints and transformation logic.

Examples include:

* which entities may traverse a connection;
* whether an item can be transferred;
* how resources regenerate;
* how ownership changes;
* how local laws affect actions;
* how environmental conditions influence outcomes;
* how time transforms state.

Rules MUST be evaluated by the authoritative runtime.

Rules MUST NOT depend on client implementation.

Rules MUST be:

* explicit;
* deterministic where possible;
* testable;
* observable through outcomes;
* composable;
* scoped.

---

# Rule Scope

Rules may apply at different scopes.

```text
Runtime Rule
    ↓
World Rule
    ↓
Boundary Rule
    ↓
Entity Rule
    ↓
Relationship Rule
    ↓
Action-Specific Rule
```

Examples:

* a Runtime Rule requires all state changes to produce events;
* a World Rule defines the global time scale;
* a Boundary Rule prohibits fire inside a protected archive;
* an Entity Rule defines that a sealed container cannot be opened;
* a Relationship Rule allows members of an organization to access a building;
* an Action Rule requires a suitable tool to cut a tree.

Rule precedence MUST be explicit.

Conflicting rules MUST NOT be resolved implicitly.

---

# Local Reality

Different boundaries may have different conditions while belonging to the same World.

Examples:

* weather differs between regions;
* laws differ between cities;
* resources differ between ecosystems;
* languages differ between communities;
* time perception differs inside specialized simulations;
* access rules differ between institutions.

Local variation MUST NOT require separate Worlds.

A new World should only be created when a separate simulation boundary is required.

---

# Multiple Worlds

A Nexus deployment MAY host multiple Worlds.

Each World MUST have:

* independent identity;
* independent state;
* independent timeline;
* independent history;
* independent rule context.

Worlds MUST NOT share mutable state implicitly.

Interaction between Worlds MUST occur through explicit cross-world protocols or events.

A World is not equivalent to a game server instance.

Multiple runtime processes may support one World.

One process may support multiple Worlds.

The conceptual model remains independent of deployment topology.

---

# World Creation

Creating a World establishes:

* World identity;
* initial World Time;
* initial rules;
* initial spatial topology;
* initial entities;
* initial relationships;
* initial scheduled consequences;
* initial state;
* history origin.

World creation MUST be represented explicitly.

A World MUST NOT appear as an undocumented side effect of process startup.

The origin of a World is part of its history.

---

# World Lifecycle

A World may have lifecycle states such as:

* planned;
* initializing;
* active;
* administratively suspended;
* read-only;
* archived;
* restored;
* terminated.

A World lifecycle state MUST NOT be confused with the presence of connected players.

An active World with zero connected players remains active.

Archiving a World is an administrative decision, not a consequence of inactivity.

---

# World Independence

A World MUST remain logically independent from:

* client availability;
* player presence;
* rendering frequency;
* network traffic;
* process restarts;
* deployment changes.

This does not mean infrastructure can never fail.

It means infrastructure failure MUST be treated as interruption of runtime availability, not as a valid change in World Reality.

When runtime availability is restored, the World SHOULD resume from its last authoritative state and history.

---

# Inactive Periods

When no actors are generating actions, the World may still change through scheduled consequences.

Examples:

* crops mature;
* structures decay;
* weather transitions;
* contracts expire;
* debts become due;
* resources regenerate;
* organizations complete decisions;
* transported goods arrive.

The runtime MUST NOT require continuous frame processing to model these changes.

Time-based changes SHOULD be represented as scheduled domain events or deterministic consequences evaluated at explicit times.

---

# Scheduled Consequences

A Scheduled Consequence represents a potential future state transition.

It is not yet a fact.

Examples:

* a crop is expected to mature;
* a building is expected to finish construction;
* a route is expected to reopen;
* a storm is expected to reach a region;
* a contract is expected to expire.

When its scheduled time arrives, the runtime MUST reevaluate current reality before producing a domain event.

This prevents future assumptions from bypassing validation.

Example:

A building completion was scheduled.

Before completion, the building was destroyed.

The scheduled consequence MUST NOT produce `BuildingCompleted`.

It may instead produce:

* `ScheduledActionCancelled`;
* `ConstructionFailed`;
* no domain event, depending on the defined model.

Scheduled consequences are intentions of the simulation.

Events remain facts.

---

# Environmental Systems

Environmental systems are part of the World when they influence reality.

Examples include:

* weather;
* climate;
* ecosystems;
* resource cycles;
* disease;
* pollution;
* fire;
* water flow;
* decay.

Environmental systems MUST follow the same architectural rules as all other systems.

They MUST NOT mutate World State directly.

They MUST produce events through the EARST execution process.

Environmental systems MUST NOT receive architectural privilege merely because they are automated.

---

# Institutions and Collective Entities

A World may contain entities that represent collective structures.

Examples:

* communities;
* cities;
* guilds;
* governments;
* markets;
* religions;
* companies;
* armies;
* courts.

These structures SHOULD be represented as entities when they possess:

* identity;
* state;
* membership;
* authority;
* relationships;
* history;
* lifecycle;
* capacity to act.

A city is not merely a boundary.

It may be:

* a spatial boundary;
* an institutional entity;
* a set of relationships;
* a body of local rules.

These concepts MUST remain distinguishable even when they refer to the same real-world abstraction.

---

# World and Application Separation

Nexus simulates Worlds.

Applications define specific configurations of Worlds.

For example, Living World may define:

* a survival-oriented ruleset;
* a specific initial topology;
* specific entity types;
* crafting knowledge;
* resource behavior;
* social systems.

Those definitions belong to the application domain.

The Nexus World Model MUST remain generic.

The runtime MUST NOT assume:

* fantasy settings;
* medieval economies;
* human players;
* planets;
* health points;
* combat;
* magic;
* fixed professions;
* quests.

---

# World Projections

A World Projection is a read-oriented representation derived from authoritative state and history.

Examples include:

* nearby entities;
* regional market conditions;
* a textual room description;
* a map;
* a player's known history;
* an administrative dashboard;
* an AI context window.

Projections are not authoritative.

They MAY be:

* filtered;
* cached;
* delayed;
* localized;
* observer-specific;
* incomplete.

Actions MUST be validated against authoritative reality, not against client projections.

---

# Perception

Observers do not necessarily perceive all of reality.

Perception is a projection constrained by:

* location;
* visibility;
* knowledge;
* permissions;
* sensory capability;
* communication;
* historical awareness;
* application rules.

The World contains authoritative truth.

Observers receive permitted interpretations of that truth.

Example:

The World knows that an entity is inside a concealed room.

A player without sufficient knowledge or access may not perceive the room or entity.

Hidden information MUST still be explicit in authoritative state.

It MUST NOT exist only as conditional client behavior.

---

# Discovery

Discovery changes what an observer knows.

It does not necessarily change what exists.

Example:

An island exists before a player discovers it.

The discovery may generate:

* `LocationDiscovered`;
* `MapUpdated`;
* `KnowledgeAcquired`;
* reputation consequences;
* historical attribution.

The island MUST NOT be created merely because it became visible to an observer, unless procedural creation is explicitly part of the application rules.

---

# Procedural Reality

Nexus MAY support procedural generation.

Procedural generation MUST distinguish between:

* generating a representation;
* generating authoritative reality.

If procedural content becomes part of the World, its creation MUST be explicit and reproducible.

Randomness MUST be deterministic when replay or reconstruction is required.

Generated entities, boundaries, and relationships MUST follow the same identity and event rules as manually defined ones.

Procedural generation MUST NOT bypass the World Model.

---

# Causality

The World Model SHOULD preserve causal relationships between events when meaningful.

Examples:

```text
TreeCut
    caused
ResourceProduced
    enabled
ItemCrafted
    contributed_to
BridgeCompleted
```

Causality supports:

* historical explanation;
* debugging;
* reputation;
* provenance;
* AI reasoning;
* narrative summaries.

Not every event requires a complete causal graph.

However, systems that depend on attribution MUST preserve relevant causal information.

---

# Provenance

World objects and structures SHOULD preserve provenance.

Provenance may include:

* creator;
* contributors;
* source materials;
* production location;
* creation time;
* transformation history;
* ownership history.

Provenance is a core mechanism for making the World remember.

Examples:

* a tool remembers who forged it;
* a bridge remembers its contributors;
* a market remembers its founder;
* an artifact remembers its materials;
* a settlement remembers its first inhabitants.

Provenance MUST derive from authoritative events.

It MUST NOT be manually fabricated by clients.

---

# Consistency

A World MUST present one coherent authoritative reality.

This does not require every observer to receive every update simultaneously.

It requires that conflicting authoritative outcomes cannot both be valid.

Examples of invalid authoritative contradictions:

* one entity exists in two exclusive boundaries at the same World Time;
* one item has two exclusive owners;
* one event has two different payloads;
* one connection is both permanently destroyed and traversable without an intervening event.

Consistency guarantees are defined more precisely by persistence and distributed runtime decisions.

The World Model requires contradictions to be identifiable and resolvable.

---

# Determinism

Given:

* the same initial World State;
* the same ordered events;
* the same rule versions;
* the same explicit random inputs;
* the same World Time semantics;

the resulting World State SHOULD be identical.

Determinism enables:

* reconstruction;
* replay;
* testing;
* debugging;
* simulation branches;
* historical verification.

Rules that depend on external services MUST capture relevant outcomes as events rather than relying on unavailable future recomputation.

---

# Versioned Rules

World rules evolve over time.

Rule changes MUST be explicit.

Historical events MUST retain the meaning they had when they occurred.

A replay system MUST know which rule version interpreted an action or applied an event when this affects deterministic reconstruction.

Rule versioning MUST NOT silently reinterpret history.

Applications MAY migrate current state, but MUST preserve historical integrity.

---

# The World and EARST

The World Model defines the domain within which the EARST Execution Model operates.

```text
Entity
    exists within
World

Action
    requests change within
World

Event
    records fact within
World

State
    represents current
World

Time
    orders evolution of
World
```

EARST explains how the World changes.

The World Model explains what is changing.

No World subsystem may bypass EARST.

---

# Example: Building a Bridge

The following example illustrates the relationship between topology, entities, rules, events, and state.

Initial topology:

```text
West Bank
    │
    └── River separates
            │
            └── East Bank
```

Initial reality:

* West Bank and East Bank are separate boundaries.
* No traversable connection exists.
* A river entity occupies the separating region.
* Materials exist in the World.
* Players may contribute to construction.

Actions:

```text
ContributeMaterial
BeginConstruction
ContinueConstruction
```

Events:

```text
MaterialContributed
ConstructionStarted
ConstructionProgressed
BridgeCompleted
```

Resulting topology:

```text
West Bank
    │
    └── BridgeConnection
            │
            └── East Bank
```

The bridge is:

* an entity;
* a spatial connection;
* an authored structure;
* a historical result;
* a potential object of ownership, maintenance, decay, or destruction.

The World changed because accepted actions produced events.

The client may render this change visually, textually, or not at all.

---

# Example: A World Without Players

Consider a World with no connected players.

Scheduled consequences include:

* rain ending at World Time 08:00;
* crops maturing at 09:30;
* a trade caravan arriving at 10:00;
* a contract expiring at 12:00.

The runtime evaluates each scheduled consequence at the appropriate World Time.

The World changes.

No player is required.

When a player reconnects later, they observe the resulting reality.

This behavior is mandatory for a persistent World.

---

# Example: Multiple Representations

The authoritative topology contains:

```text
Village
    connected_by Road
        to Forest
```

A terminal client displays:

```text
North: Forest
```

A two-dimensional client displays a road between two map regions.

A three-dimensional client displays a traversable landscape.

An AI agent receives structured relationships.

All observe the same reality.

None defines it.

---

# Normative Requirements

A Nexus World:

* MUST have stable identity;
* MUST have explicit World Time;
* MUST contain authoritative state;
* MUST maintain explicit spatial topology;
* MUST represent entities through stable identities;
* MUST represent meaningful relationships explicitly;
* MUST continue independently of observers;
* MUST change only through events;
* MUST preserve historical facts required for reconstruction and attribution;
* MUST keep representation outside the runtime;
* MUST treat clients as non-authoritative observers;
* MUST model scheduled consequences as future possibilities, not completed facts;
* MUST allow deterministic interpretation where reconstruction is required.

A Nexus World SHOULD:

* preserve provenance;
* preserve meaningful causality;
* support multiple client representations;
* support nested boundaries;
* keep rule scope explicit;
* remain independent from deployment topology;
* allow historical queries;
* support zero-player evolution.

A Nexus World MAY:

* contain procedural regions;
* host artificial agents;
* model abstract or non-geographic spaces;
* support accelerated World Time;
* interact with other Worlds through explicit interfaces.

---

# Anti-Patterns

## Player-Centered Existence

Creating or updating the World only when players are connected.

Why it fails:

The World becomes a session rather than persistent reality.

---

## Map as Authority

Treating a visual map, tile grid, or scene graph as authoritative World State.

Why it fails:

Representation becomes inseparable from reality.

---

## Implicit Topology

Deriving traversal or containment only from rendering coordinates.

Why it fails:

Non-graphical clients cannot interpret the World reliably.

---

## Privileged Player Collections

Maintaining separate architectural paths for players, NPCs, and other entities without domain justification.

Why it fails:

The World becomes coupled to one application type.

---

## Direct Scheduled Mutation

Changing future state directly when a timer is created.

Why it fails:

Reality may change before the scheduled time.

---

## Observer-Dependent Rules

Making an event occur only because a player is currently looking at the relevant location.

Why it fails:

Reality becomes dependent on observation.

---

## Hidden External Truth

Depending on external systems without recording their results as authoritative events.

Why it fails:

History cannot be reconstructed deterministically.

---

## World Equals Process

Treating process lifecycle as World lifecycle.

Why it fails:

Deployments, crashes, and migrations become unintended domain events.

---

## Unscoped Rules

Applying rules without explicit World, boundary, entity, or action scope.

Why it fails:

Behavior becomes unpredictable and difficult to compose.

---

# Architectural Consequences

The World Model creates the following consequences.

## Rendering Is Fully Decoupled

The same World can support multiple client types without changing authoritative reality.

---

## Space Is Semantic

The runtime reasons about boundaries and relationships, not pixels.

---

## Persistence Is Structural

The World remains valid across disconnected sessions and infrastructure changes.

---

## History Becomes Queryable

The runtime can explain current state through past events.

---

## Identity Is Universal

Players, organizations, buildings, items, and environmental systems may participate through the same foundational identity model.

---

## Time Drives Reality

World evolution does not depend on rendering frames or player presence.

---

## Applications Configure Worlds

Specific games define rules and content without redefining the runtime's concept of reality.

---

# Design Checklist

Before introducing a World-level concept, answer:

1. Is this part of authoritative reality or only a representation?

2. Does it require stable identity?

3. Is it an entity, boundary, relationship, rule, event, state projection, or scheduled consequence?

4. What is its scope?

5. How does it behave when no observers are connected?

6. How is it represented in World Time?

7. Which events create, change, or terminate it?

8. Can its history and provenance be reconstructed?

9. Does it depend on a specific client?

10. Does it preserve the Twelve Laws of Nexus?

---

# Relationship with EARST

The World Model provides the spatial and rule context in which EARST executes.

EARST means Entity, Action, Resolution, State, and Time (`adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md`).

World Reality evolves only through that model.

---

# Relationship with Other Documents

This document depends on:

* `000_PHILOSOPHY.md`
* `002_VISION.md`
* `003_PRINCIPLES.md`
* `004_NEXUS_ARCHITECTURE.md`
* `adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md`

This document establishes the foundation for:

* `006_ENTITY_SYSTEM.md`
* `007_PLAYER_MODEL.md`
* `008_REPUTATION.md`
* `009_SKILLS.md`
* `012_EVENTS.md`
* `013_NETWORK_PROTOCOL.md`
* `014_PERSISTENCE.md`
* `016_CLIENTS.md`

---

# Final Statement

A Nexus World is not created by observation.

It is not defined by a map.

It is not suspended by absence.

It is a persistent, bounded reality composed of identities, topology, relationships, rules, state, time, and history.

Observers may enter.

Observers may leave.

Reality continues.

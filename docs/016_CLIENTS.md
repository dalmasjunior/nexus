# Nexus Client and Observer Model

> **"Clients are lenses. Observers perceive. The World remains unchanged."**

---

* Project: Nexus
* Document: 016_CLIENTS
* Status: Draft
* Version: 1.1
* Last Updated: 2026-07-14

---

# Abstract

This document defines the conceptual Client and Observer Model of the Nexus Runtime.

Nexus does not define a Client as the owner of a Player, the source of World truth, or a mandatory graphical interface.

A Client is software that allows an Observer to interact with permitted representations of World Reality.

The World exists independently of Clients.

An Observer receives a projection of Reality according to:

* identity;
* authority;
* perception;
* Knowledge;
* location;
* relationships;
* privacy;
* World Rules;
* requested purpose.

A Representation transforms that projection into a form suitable for a person, machine, interface, or external system.

A Lens defines how Reality is selected, filtered, interpreted, and presented for a particular observational purpose.

Possible Clients include:

* terminal applications;
* text-based MUD interfaces;
* web applications;
* desktop applications;
* mobile applications;
* two-dimensional graphical Clients;
* three-dimensional graphical Clients;
* virtual reality interfaces;
* audio interfaces;
* accessibility tools;
* Discord integrations;
* AI agents;
* replay systems;
* administrative consoles;
* monitoring systems;
* debugging tools.

These Clients may observe the same World through different Lenses without creating different realities.

The Client and Observer Model exists to preserve the separation between authoritative simulation and representation.

---

# Scope

This document defines:

* Client;
* Observer;
* Observer identity;
* Observer context;
* Lens;
* Representation;
* Projection;
* perception;
* presentation;
* interaction;
* multiple Clients;
* multiple Observers;
* spectators;
* replay;
* administrative observation;
* accessibility;
* terminal and graphical Clients;
* Client caches;
* optimistic presentation;
* prediction;
* reconciliation;
* synchronization;
* offline behavior;
* localization;
* Client extensions;
* Client trust boundaries;
* interaction with EARST.

This document does not define:

* one mandatory user interface;
* one rendering engine;
* one graphical framework;
* one Client programming language;
* one Client deployment model;
* one transport protocol;
* specific asset formats;
* specific input devices;
* application-specific user experience;
* final authentication implementation;
* detailed security policies.

Those concerns belong to applications, implementations, or later Architecture Decision Records.

---

# Core Position

Nexus follows the Observer Principle:

> Reality does not require observers to exist.

The Client architecture follows from that principle.

```text id="cli01"
World Reality
        │
        ▼
Authoritative State and Events
        │
        ▼
Projection
        │
        ▼
Observer Lens
        │
        ▼
Representation
        │
        ▼
Client
```

The Client does not receive Reality itself.

It receives an authorized representation derived from Reality.

---

# Definition of Client

A Client is a software system that communicates with Nexus to:

* establish Sessions;
* identify an Observer;
* request projections;
* subscribe to updates;
* render representations;
* collect input;
* submit Actions;
* reconcile local State;
* display errors and uncertainty.

A Client is replaceable.

The World is not.

---

# Client Is Not Observer

A Client is software.

An Observer is the identity and context through which Reality is perceived.

One Observer may use multiple Clients.

One Client may host multiple Observers.

Example:

```text id="cli02"
Observer:
player_42

Clients:
- browser
- mobile application
- terminal
```

The Observer continuity remains stable across Client changes.

---

# Observer

An Observer is a persistent or temporary observational context authorized to receive selected projections of World Reality.

An Observer answers:

> From whose perspective, under which permissions, and for which purpose is Reality being perceived?

An Observer may represent:

* Player;
* controlled Entity;
* institution;
* spectator;
* administrator;
* AI agent;
* replay process;
* public audience;
* monitoring system;
* debugger;
* external integration.

---

# Observer Identity

Every Observer requiring continuity, permissions, subscriptions, or history SHOULD have stable identity.

Observer identity MUST remain distinct from:

* Client identity;
* Session identity;
* Connection identity;
* Participant identity;
* Player identity;
* Entity identity;
* Account identity.

An Observer may reference these identities as part of its context.

---

# Observer Context

Observer Context defines the conditions under which a projection is produced.

It MAY include:

```text id="cli03"
Observer ID
Participant ID
Player ID
Controlled Entity
World ID
Location
Knowledge Scope
Perception Scope
Authorization Scope
Institutional Role
Lens
Locale
Historical Position
Privacy Policy
```

Observer Context influences what may be observed.

It MUST NOT change authoritative Reality.

---

# Observer Lifecycle

A generic Observer lifecycle may include:

```text id="cli04"
Created
    ↓
Authorized
    ↓
Active
    ↓
Suspended
    ↓
Inactive
    ↓
Terminated
```

An Observer may survive multiple Sessions and Connections.

Applications MAY use ephemeral Observers for temporary projections.

---

# Observer Is Not Necessarily a Player

An Observer may exist without Player participation.

Examples include:

* public spectator;
* administrator;
* replay process;
* server monitor;
* AI historian;
* external analytics consumer.

A Player may also possess multiple Observer contexts.

Example:

* embodied character perspective;
* institution management perspective;
* public spectator perspective.

---

# Observation

Observation is the authorized acquisition of a projection or representation of Reality.

Observation may be:

* current;
* historical;
* live;
* delayed;
* local;
* global;
* public;
* private;
* administrative;
* filtered;
* aggregated.

Observation does not mutate Reality unless the act of observing itself has explicit World consequences.

---

# Observation With World Consequences

Some observations are domain Actions.

Examples include:

* opening a sealed document;
* examining a hidden object;
* performing a medical inspection;
* activating surveillance equipment;
* searching a private container.

These operations MUST be modeled as Actions.

The resulting Knowledge or perception changes through Events.

A simple query MUST NOT bypass those rules.

---

# Passive Observation

Passive Observation reads an already permitted projection without changing World State.

Examples include:

* viewing known inventory;
* reading public Market data;
* displaying current location;
* receiving visible nearby Events.

---

# Perception

Perception determines which parts of Reality are available to an Observer.

Perception may depend on:

* controlled Entity;
* sensory capability;
* location;
* distance;
* visibility;
* sound;
* equipment;
* environmental conditions;
* Knowledge;
* identity recognition;
* institutional authority;
* privacy;
* communication channels.

The runtime owns perception rules.

Clients own presentation.

---

# Perception Is Not Rendering

Perception answers:

> What may the Observer know?

Rendering answers:

> How is that information presented?

Example:

```text id="cli05"
Perception:
An unidentified Entity is nearby.

Terminal representation:
"Someone is standing to the north."

Graphical representation:
An obscured silhouette.

Audio representation:
Footsteps from the north.

AI representation:
entity_present:
  identity_known: false
  direction: north
```

All representations share one permitted perception.

---

# Lens

A Lens is a defined transformation between an Observer Context and a Representation.

A Lens determines:

* which projection is requested;
* which fields are selected;
* which abstractions are used;
* which details are omitted;
* which perspective is applied;
* which consistency is required;
* which presentation semantics are preferred.

---

# Lens Is Not Authority

A Lens cannot reveal information the Observer is not authorized to perceive.

A Lens may reduce or transform information.

It MUST NOT expand visibility beyond the Observer Context.

---

# Lens Types

Possible Lenses include:

* embodied Lens;
* map Lens;
* inventory Lens;
* economic Lens;
* institutional Lens;
* historical Lens;
* spectator Lens;
* accessibility Lens;
* administrative Lens;
* debugging Lens;
* AI context Lens;
* narrative Lens.

Applications MAY define new Lens types.

---

# Embodied Lens

An Embodied Lens represents Reality through a controlled Entity's perception.

It may include:

* nearby boundaries;
* visible Entities;
* available Actions;
* Entity condition;
* carried objects;
* communication;
* known relationships.

---

# Map Lens

A Map Lens represents known topology.

It MUST distinguish:

* authoritative topology;
* Observer Knowledge;
* outdated map information;
* undiscovered regions;
* uncertain routes.

A map does not define World topology.

It represents known topology.

---

# Inventory Lens

An Inventory Lens represents permitted containment and possession relationships.

It may include:

* contents;
* capacity;
* weight;
* ownership;
* condition;
* accessibility.

The Client MUST NOT calculate authoritative inventory independently.

---

# Economic Lens

An Economic Lens may include:

* visible Offers;
* known prices;
* owned resources;
* Contracts;
* obligations;
* Market projections;
* shipment status.

It MUST respect economic privacy and information asymmetry.

---

# Institutional Lens

An Institutional Lens allows authorized observation and action through a collective Entity or role.

Examples include:

* city administration;
* guild management;
* company operations;
* ship command;
* treasury.

---

# Historical Lens

A Historical Lens represents Reality at a prior World Time or Event position.

It MUST clearly distinguish historical State from current State.

Actions MUST NOT normally be submitted through a Historical Lens.

---

# Spectator Lens

A Spectator Lens observes without ordinary control authority.

It may be:

* live;
* delayed;
* public;
* location-limited;
* Player-focused;
* event-focused.

Spectator access MUST not expose private Player information.

---

# Administrative Lens

An Administrative Lens exposes elevated operational or World-management projections.

It MAY include:

* Event history;
* Entity revisions;
* control relationships;
* rule versions;
* schedule State;
* security audit references.

Administrative access requires explicit authority.

---

# Debugging Lens

A Debugging Lens exposes technical projections for development or diagnosis.

It may show:

* identifiers;
* revisions;
* component State;
* causal chains;
* projection lag;
* Event positions.

A Debugging Lens MUST NOT be available to ordinary Participants in production without authorization.

---

# AI Context Lens

An AI Context Lens creates structured context for an AI Observer or controller.

It may include:

* goals;
* local projections;
* Knowledge;
* recent Events;
* available Actions;
* memory references;
* obligations.

It follows the rules defined in `015_AI.md`.

---

# Narrative Lens

A Narrative Lens transforms structured Events and State into human-readable descriptions.

Narration may vary.

The supporting facts remain stable.

---

# Representation

A Representation is the concrete form in which a projection is expressed.

Possible forms include:

* structured data;
* text;
* ASCII;
* two-dimensional graphics;
* three-dimensional graphics;
* audio;
* haptic output;
* video;
* charts;
* natural language;
* machine-readable context.

Representation is not authoritative.

---

# Structured Representation

Structured Representation preserves machine-readable semantics.

Example:

```text id="cli06"
entity:
  id: entity_42
  identity_known: false
  relative_direction: north
  distance_category: near
```

Structured data SHOULD be used beneath presentation where practical.

---

# Text Representation

Text Representation may describe Reality using natural language.

Example:

> An unknown traveler is standing near the northern road.

Text may be localized, stylistic, abbreviated, or generated.

The underlying projection remains structured.

---

# Graphical Representation

A Graphical Representation may use:

* sprites;
* tiles;
* models;
* lighting;
* particles;
* animation;
* user-interface elements.

Graphical choices MUST NOT define World rules.

---

# Audio Representation

An Audio Representation may communicate:

* location;
* direction;
* events;
* communication;
* warnings;
* environmental conditions.

Audio Clients may provide complete access without graphical rendering.

---

# Haptic Representation

Haptic interfaces MAY represent:

* collision;
* direction;
* alerts;
* environmental effects;
* Entity condition.

The same Observer projection may support different sensory representations.

---

# Representation Fidelity

Representations may differ in fidelity.

Examples include:

* full graphical view;
* textual summary;
* compact mobile view;
* AI structured context;
* low-bandwidth mode.

Lower fidelity MUST NOT change authoritative possibilities.

---

# Representation Loss

A Representation may omit details.

Omission MUST NOT imply those details do not exist.

Example:

A text Client may not display every decorative property.

The properties remain part of Reality if authoritative.

---

# Representation Error

A Client may render a projection incorrectly.

This is a Client defect.

It does not alter World Reality.

---

# Representation Version

Public representations and projection schemas SHOULD be versioned when Clients depend on them.

Representation versioning is separate from Event schema versioning.

---

# Observer Projection

An Observer Projection is a read model produced specifically for one Observer Context or Lens.

It may contain:

* perceived State;
* known entities;
* known relationships;
* available Actions;
* recent relevant Events;
* historical information;
* uncertainty;
* presentation metadata.

---

# Projection Authority

A projection is derived.

It is not authoritative for writes.

Clients MUST NOT submit a modified projection as State replacement.

---

# Projection Identity

Persistent projections SHOULD have stable identity or clear scope.

Example:

```text id="cli07"
projection:
  observer: observer_42
  lens: embodied
  world: world_1
  scope: boundary_village
```

---

# Projection Revision

A projection SHOULD identify the authoritative Event position or revision from which it was derived.

This supports:

* synchronization;
* cache validation;
* stale detection;
* reconciliation;
* debugging.

---

# Projection Consistency

A projection MAY be:

* strongly consistent;
* session-consistent;
* eventually consistent;
* historical;
* delayed;
* cached.

Consistency must be explicit when it affects Client behavior.

---

# Projection Freshness

Projection messages SHOULD expose:

* generated time;
* source revision;
* last Event position;
* consistency type.

---

# Projection Filtering

Projection filtering may depend on:

* authorization;
* perception;
* Knowledge;
* privacy;
* Lens;
* bandwidth;
* Client capability;
* relevance.

Security filtering MUST occur before transmission.

---

# Projection Aggregation

A projection may aggregate many Events into one observer-friendly view.

Example:

```text id="cli08"
Authoritative Events:
- MaterialContributed
- LaborContributed
- SupportCompleted

Projection:
"Bridge construction reached the support-complete milestone."
```

Aggregation MUST preserve enough references for explanation where needed.

---

# Projection Localization

Projection text may be localized.

Authoritative identifiers, values, and semantics MUST remain language-neutral where possible.

---

# Projection Personalization

Clients MAY personalize:

* layout;
* font;
* color;
* grouping;
* verbosity;
* controls;
* shortcuts;
* notification preferences.

Personalization MUST NOT change World authority or visibility.

---

# Available Actions Projection

A Client may receive a derived list of Actions believed to be currently available.

Example:

```text id="cli09"
available_actions:
- MoveEntity
- Speak
- InspectMarket
```

This list is advisory.

Every submitted Action is revalidated.

---

# Hidden Actions

Some possible Actions may not be exposed until the Observer:

* learns relevant Knowledge;
* discovers a Technique;
* perceives a target;
* obtains authority;
* acquires equipment;
* uses another Lens.

The Client MUST NOT be the only keeper of hidden Action rules.

---

# Interaction

Interaction is the process by which a Client converts user or machine input into structured requests and Actions.

Possible inputs include:

* keyboard;
* pointer;
* touch;
* voice;
* text command;
* gamepad;
* accessibility device;
* AI decision;
* automation.

Input form is a Client concern.

---

# Input Mapping

Clients map presentation-level input to protocol-level Actions.

Example:

```text id="cli10"
Keyboard:
Press W

Client interpretation:
Move north

Structured Action:
MoveEntity
destination: northern_connection
```

The runtime validates the Action.

---

# Input Is Not Fact

Pressing a key, clicking a button, or issuing a command does not change Reality.

It requests change.

---

# Command Interface

A terminal or MUD Client may parse:

```text id="cli11"
repair bridge
```

into:

```text id="cli12"
Action:
RepairEntity

Target:
bridge_7
```

Parsing is a Client or application-layer responsibility.

---

# Ambiguous Input

Ambiguous input SHOULD produce:

* clarification;
* candidate Action list;
* safe rejection;
* contextual interpretation.

The Client MUST NOT guess high-risk Actions without confirmation.

---

# Natural Language Client

A natural-language Client may use AI to interpret input.

The AI produces structured Action proposals.

The runtime still authorizes and validates them.

---

# Multiple Clients

One Observer MAY use multiple Clients simultaneously.

Examples include:

* browser and mobile;
* terminal and graphical Client;
* accessibility Client and visual Client;
* primary Client and companion dashboard.

---

# Shared Observer State

Observer-level state may include:

* active Lens;
* preferences;
* known projection position;
* notification configuration;
* selected controlled Entity.

Applications must decide which state is shared across Clients.

---

# Client-Local State

Client-local State may include:

* window position;
* temporary selection;
* animation progress;
* unsent text;
* local settings;
* cached assets.

Client-local State is not World Reality.

---

# Conflicting Client Actions

Multiple Clients may submit conflicting Actions through the same Observer or Player.

The runtime resolves them through:

* authorization;
* revisions;
* ordering;
* domain Rules;
* concurrency control.

Clients MUST be prepared for rejection.

---

# One Client, Multiple Observers

A single Client MAY host multiple Observer contexts.

Examples include:

* split-screen;
* administrative console;
* multi-account testing;
* spectator dashboard;
* institution and character views.

Contexts MUST remain isolated.

---

# Observer Switching

A Client may switch between Observers or Lenses.

Switching MUST NOT silently transfer authority.

The runtime validates the new context.

---

# Observer Sharing

Multiple Participants MAY share one Observer context when authorized.

Examples include:

* shared institution dashboard;
* public broadcast;
* collaborative command station.

Shared observation does not automatically imply shared Action authority.

---

# Broadcast Observer

A Broadcast Observer produces a projection intended for many Clients.

Examples include:

* public event stream;
* tournament view;
* city display;
* Twitch audience;
* public dashboard.

A Broadcast Observer may support thousands of Clients without creating thousands of independent World projections.

---

# Audience Client

An Audience Client consumes a Broadcast Observer projection.

It may not possess Player identity or Action authority.

---

# Spectators

Spectators are Observers without ordinary Entity control.

They may receive:

* delayed Events;
* selected locations;
* public history;
* curated narrative;
* Player-focused views.

---

# Spectator Delay

A delay may prevent unfair information transfer.

The delay MUST be implemented server-side or by a trusted projection service.

---

# Spectator Privacy

Spectator projections MUST remove:

* private communication;
* hidden inventory;
* concealed identities;
* secret strategies;
* personal Account information.

---

# Replay

Replay is an Observer mode over historical Events or reconstructed State.

Replay does not normally interact with current authoritative Reality.

---

# Replay Observer

A Replay Observer has:

* historical starting position;
* replay timeline;
* Lens;
* authorized history scope;
* playback state.

Playback controls are not World Actions.

---

# Replay Speed

Replay may:

* pause;
* accelerate;
* step;
* rewind;
* jump.

These operations modify Replay Observer state.

They do not modify World Time.

---

# Historical Representation

Clients MUST clearly identify when displaying historical rather than current Reality.

This prevents users from submitting Actions against obsolete views accidentally.

---

# Branch Simulation Client

A Client MAY observe and interact with a non-authoritative simulation branch.

The branch identity MUST be visible.

Actions in the branch MUST NOT affect the authoritative World.

---

# Administrative Client

An Administrative Client provides controlled access to administrative Lenses and Actions.

It SHOULD separate:

* observation;
* diagnosis;
* proposal;
* execution;
* audit.

---

# Administrative Confirmation

High-impact administrative Actions SHOULD require stronger confirmation.

Examples include:

* World suspension;
* Entity termination;
* ownership correction;
* rule activation;
* restoration;
* privacy export.

---

# Administrative Client Is Not Authority

The administrative Client transports requests.

Authority remains in runtime authorization and governance.

---

# Monitoring Client

A Monitoring Client observes infrastructure metrics and runtime health.

It may view:

* Event latency;
* projection lag;
* storage health;
* AI failures;
* active Sessions;
* schedule backlog.

Operational monitoring is not automatically part of World Reality.

---

# Debug Client

A Debug Client supports developers and testers.

It may expose internal identities and technical data.

It MUST be disabled or restricted appropriately in production.

---

# Terminal Client

A Terminal Client represents Reality through structured text.

It may support:

* command entry;
* text descriptions;
* Event stream;
* tables;
* compact dashboards;
* scripting;
* accessibility.

A terminal Client is a first-class Client.

It is not a temporary development interface.

---

# MUD-Style Client

A MUD-style Client may represent boundaries as rooms or textual locations.

This representation MUST NOT force the World Model to become room-specific.

The same topology may be rendered graphically elsewhere.

---

# Web Client

A Web Client may provide:

* graphical or textual rendering;
* real-time subscriptions;
* local cache;
* responsive interface;
* accessibility;
* offline assets.

Browser restrictions MUST NOT influence domain semantics.

---

# Mobile Client

A Mobile Client may use:

* reduced bandwidth;
* compact projections;
* background notifications;
* intermittent connectivity;
* touch input;
* limited local resources.

Mobile limitations may alter representation fidelity.

They MUST NOT alter authority.

---

# Desktop Client

A Desktop Client may support:

* richer rendering;
* local asset cache;
* custom input;
* extensive history;
* mod support;
* multiple windows.

---

# Graphical Client

A Graphical Client renders World projections into visual scenes.

It may use any engine or framework.

The graphical engine is not part of Nexus Runtime.

---

# Two-Dimensional Client

A two-dimensional Client may render:

* tiles;
* isometric spaces;
* diagrams;
* maps;
* sprites.

The underlying World remains topology and Entities.

---

# Three-Dimensional Client

A three-dimensional Client may introduce:

* coordinates;
* models;
* animation;
* camera;
* lighting;
* collision visualization.

Authoritative movement and interaction remain runtime concerns.

---

# Virtual Reality Client

A VR Client may provide immersive representation and input.

It MUST still:

* submit Actions;
* receive projections;
* reconcile State;
* respect Observer visibility;
* remain non-authoritative.

---

# Discord Client

A Discord integration may:

* display Events;
* support communication;
* submit limited Actions;
* manage notifications;
* represent institutional channels.

Discord identity MUST be mapped to Nexus Participant or Session identity explicitly.

---

# AI Client

An AI Client consumes structured projections and submits structured Action proposals.

It follows `015_AI.md`.

---

# Accessibility Client

Accessibility is not a secondary representation concern.

Nexus SHOULD permit Clients optimized for:

* screen readers;
* keyboard-only navigation;
* voice control;
* high contrast;
* low vision;
* hearing impairment;
* motor limitations;
* cognitive accessibility;
* reduced motion.

Because Reality is separated from representation, accessibility Clients can expose the same World through alternative modalities.

---

# Semantic Accessibility

Projections SHOULD expose semantic structure rather than only visual geometry.

Examples include:

* role;
* label;
* direction;
* distance category;
* interaction;
* status;
* hierarchy;
* relationship.

---

# Audio Navigation

An accessibility Client may represent topology through:

* directional sound;
* spoken connections;
* distance cues;
* landmark descriptions.

---

# Reduced Motion

Graphical Clients SHOULD allow animation reduction without altering World timing.

---

# Input Accessibility

Alternative input methods may map to the same structured Actions.

---

# Localization

Clients may localize:

* labels;
* descriptions;
* errors;
* dates;
* numbers;
* units;
* narrative.

Domain identifiers and authoritative semantics remain stable.

---

# Locale

An Observer or Client may specify locale preferences.

Locale MUST NOT be confused with Entity language Knowledge.

A Player may prefer Portuguese interface while controlling an Entity that does not know Portuguese in the World.

---

# Interface Language Versus World Language

Interface language supports the human user.

World language is part of Entity Knowledge and communication.

The two concepts MUST remain distinct.

---

# Units

Clients may display different measurement units.

Authoritative values SHOULD use stable canonical units or explicit unit metadata.

---

# Time Representation

Clients may display:

* World Time;
* local calendar;
* Wall Clock;
* elapsed duration;
* historical time.

The type of time MUST be explicit.

---

# Client Cache

Clients MAY cache:

* assets;
* projections;
* Event positions;
* known topology;
* localization;
* historical summaries.

Client cache is non-authoritative.

---

# Cached Projection

A cached projection SHOULD retain:

* World;
* Observer;
* Lens;
* revision;
* Event position;
* schema version;
* generated time.

---

# Cache Invalidation

Clients should invalidate or refresh caches based on:

* revision;
* Event position;
* schema version;
* permission change;
* World change;
* Session change.

---

# Stale Cache

A stale cache may support offline browsing or loading.

It MUST be clearly identified as potentially outdated.

---

# Offline Client

An offline Client may:

* display cached history;
* prepare Actions;
* edit drafts;
* inspect known topology;
* queue low-risk intentions.

Queued Actions are not facts.

---

# Offline Actions

When connectivity returns, queued Actions are submitted against current Reality.

They may be rejected.

The Client MUST NOT assume offline intent succeeded.

---

# Offline Conflict

The Client SHOULD help reconcile:

* stale targets;
* changed ownership;
* moved Entities;
* expired Offers;
* changed permissions;
* completed Processes.

---

# Synchronization

Clients synchronize through:

* Snapshots;
* revisions;
* Event positions;
* subscriptions;
* deltas;
* resynchronization.

The protocol is defined in `013_NETWORK_PROTOCOL.md`.

---

# Initial State

A Client entering an Observer context SHOULD receive a coherent initial projection and continuation position.

---

# Incremental Update

After initial synchronization, the Client may receive:

* Event projections;
* State deltas;
* replacement Snapshots;
* aggregated changes.

---

# Gap Detection

Clients MUST detect missing revisions or sequence gaps when ordered updates are required.

---

# Resynchronization

A Client requests resynchronization when:

* gap exists;
* cache is corrupt;
* schema changes;
* authorization changes;
* resume position expires;
* projection base is unavailable.

---

# Optimistic Presentation

A Client MAY immediately represent a pending Action before authoritative confirmation.

Examples include:

* movement animation;
* button state;
* pending inventory transfer;
* provisional chat display.

Optimistic presentation MUST be visually or internally distinguishable from committed Reality.

---

# Pending State

A Client may maintain local pending State.

Pending State is not authoritative.

It SHOULD be tied to Action identity.

---

# Prediction

Prediction estimates future authoritative State to reduce perceived latency.

Prediction MAY be useful for:

* movement;
* animation;
* local interaction;
* UI responsiveness.

Prediction MUST not bypass server authority.

---

# Predicted State

Predicted State MUST remain separate from:

* confirmed State;
* cached State;
* historical State;
* pending Action.

---

# Reconciliation

When authoritative Event or State arrives, the Client compares it with prediction.

Possible outcomes:

* prediction confirmed;
* prediction corrected;
* Action rejected;
* partial outcome;
* additional consequences.

---

# Correction

Clients SHOULD correct representation gracefully.

They MUST NOT conceal authoritative divergence.

---

# Rollback in Client

A Client MAY roll back predicted presentation.

This is not World rollback.

---

# Latency Compensation

Clients MAY compensate visually for latency.

They MUST not invent hidden World outcomes.

---

# Rendering Loop

A graphical Client may use a rendering loop.

The Nexus Runtime does not.

The Client rendering loop consumes projections.

It does not drive World simulation.

---

# Client Simulation

Clients MAY simulate:

* animation;
* particles;
* camera;
* interpolation;
* non-authoritative effects;
* prediction.

They MUST NOT simulate authoritative domain outcomes independently.

---

# Interpolation

Interpolation may smooth movement between confirmed States.

It does not create new domain positions.

---

# Extrapolation

Extrapolation predicts short-term presentation.

It must reconcile with authoritative updates.

---

# Animation

Animation represents State transition.

Animation duration need not equal World Action duration unless application design requires it.

---

# Cosmetic State

Purely cosmetic Client State may remain local.

Examples include:

* camera position;
* particle density;
* UI theme;
* local animation;
* sound volume.

Cosmetic State MUST NOT influence authoritative validation.

---

# Client Assets

Assets may include:

* images;
* models;
* sounds;
* fonts;
* localization;
* shaders;
* animations.

Assets are representation resources.

They are not World Entities unless application rules explicitly model them.

---

# Asset Identity

Clients MAY use stable asset references in projections.

Asset references MUST not encode authoritative domain behavior.

---

# Missing Asset

A Client missing an asset SHOULD use fallback representation.

The World remains valid.

---

# Client Extensions

Clients MAY support extensions or plugins.

Extensions may alter:

* presentation;
* layout;
* input mapping;
* analysis;
* accessibility;
* notification.

Extensions MUST NOT gain greater authority than the Client Session.

---

# Client Mod

A Client-side mod affects representation or input.

It MUST NOT change World Rules.

---

# Trusted Extension

Some extensions may receive additional permissions.

Those permissions require explicit authorization and security review.

---

# Untrusted Client

All ordinary Clients are untrusted.

The runtime MUST assume Clients may:

* send malformed input;
* lie about State;
* replay messages;
* automate Actions;
* expose private data;
* alter presentation;
* omit updates.

Server authority protects Reality.

---

# Client Integrity

Nexus does not rely on Client binary integrity for authoritative correctness.

Anti-cheat mechanisms MAY exist.

They are supplemental.

---

# Client Automation

Players may automate Client input.

Applications may regulate automation through policy and rate limits.

The runtime still validates every Action.

---

# Information Advantage

Clients may provide better visualization, search, or analysis.

Applications should decide which advantages are acceptable.

The runtime MUST not depend on weak Clients for secrecy.

---

# Hidden Data

Clients MUST NOT receive hidden authoritative data.

Obfuscation in Client code is not security.

---

# Local Secrets

Clients may store:

* Session credentials;
* resume tokens;
* local preferences.

Secrets require secure storage according to platform capabilities.

---

# Session Isolation

Clients hosting multiple Observers or Accounts MUST isolate:

* credentials;
* caches;
* projections;
* history;
* control contexts.

---

# Client Failure

Client failure MUST NOT stop the World.

The Observer Session may:

* remain resumable;
* expire;
* release subscriptions;
* preserve control according to application policy.

---

# Client Crash

A Client crash is not a World Event unless its consequences become meaningful through explicit application Rules.

---

# Disconnect

Connection loss MUST NOT automatically remove Entities or cancel Processes.

---

# Notification

A Client may display notifications derived from:

* Event projections;
* State changes;
* scheduled reminders;
* local preferences.

Notifications are representation.

---

# Notification Priority

Clients may prioritize:

* direct threats;
* Action results;
* Contracts;
* communication;
* economy;
* administration.

Priority does not alter Event importance in authoritative history.

---

# Notification Aggregation

Multiple Events may become one notification.

The supporting Event references SHOULD remain available.

---

# Client-Side History

Clients may store observer-visible history.

This history is a cache or projection.

It is not the authoritative Event Store.

---

# Bookmarks

Observers MAY bookmark:

* Entities;
* Events;
* locations;
* Contracts;
* timelines.

Bookmarks may be Client-local, Observer-level, or World Entities depending on design.

The boundary MUST be explicit.

---

# Notes

Private notes may belong to:

* Client-local State;
* Player data;
* Entity Knowledge;
* World document Entity.

These are different persistence and visibility models.

---

# Client Configuration

Client configuration may include:

* theme;
* layout;
* input;
* accessibility;
* notifications;
* Lens defaults;
* cache policy;
* data usage.

It MUST not alter World authority.

---

# Observer Preferences

Preferences shared across Clients may belong to Observer or Player profile State outside World Reality.

---

# Telemetry

Clients MAY send operational telemetry such as:

* crash reports;
* latency;
* rendering performance;
* feature usage.

Telemetry MUST be separated from World Actions.

---

# Analytics

Client analytics must respect privacy.

They MUST NOT become hidden World observation mechanisms.

---

# Replay Capture

A Client MAY capture received projections for local replay.

The capture reflects only what that Observer perceived.

It is not complete World history.

---

# Screenshot and Streaming

Clients may expose representations externally through screenshots or streaming.

The runtime cannot assume observer-visible information remains private after delivery.

Sensitive data should not be delivered unless authorized.

---

# Public Representation

A public Client or broadcast Lens SHOULD be designed with redistribution in mind.

---

# Observer Privacy

Different Clients attached to the same Observer may receive the same permitted data.

Applications MAY allow per-Client restrictions.

---

# Security Revocation

When permissions are revoked, Clients must:

* stop receiving new protected projections;
* discard or protect sensitive caches according to policy;
* lose relevant subscriptions;
* fail future Actions.

The runtime cannot guarantee deletion of information already legitimately observed.

---

# Schema Evolution

Projection and Client schemas evolve.

Clients and runtime SHOULD negotiate compatible versions.

---

# Forward Compatibility

Clients SHOULD ignore unknown optional fields.

They MUST reject unknown critical semantics.

---

# Backward Compatibility

The runtime MAY transform current projections into older supported schemas.

It MUST not misrepresent current Reality.

---

# Client Version Policy

Applications SHOULD define:

* minimum supported version;
* deprecation;
* compatibility period;
* forced upgrade policy;
* security update policy.

---

# Thin Client

A Thin Client performs minimal local processing.

It relies on server projections for domain meaning.

---

# Thick Client

A Thick Client may include:

* local rendering engine;
* prediction;
* large asset cache;
* local search;
* advanced history;
* scripting.

It remains non-authoritative.

---

# Headless Client

A Headless Client has no human-facing interface.

Examples include:

* AI controller;
* bot;
* integration;
* testing harness;
* automation.

Headless does not imply privileged.

---

# Reference Client

The Nexus project MAY provide a Reference Client demonstrating protocol and Observer behavior.

The Reference Client MUST NOT define required representation for all applications.

---

# Client SDK

Client SDKs MAY provide:

* protocol transport;
* Session handling;
* projection models;
* Action builders;
* synchronization;
* retry;
* cache;
* schema validation.

SDKs MUST not embed authoritative World Rules as independent truth.

---

# Client Domain Helpers

SDKs MAY expose convenience functions for current protocol contracts.

The runtime remains the final validator.

---

# Generated SDK

Protocol schemas MAY generate SDK types.

Generated types do not replace semantic documentation.

---

# Testing Clients

Testing may use:

* simulated Client;
* scripted Client;
* fuzzing Client;
* latency Client;
* reconnect Client;
* malicious Client;
* accessibility Client.

---

# Client Contract Testing

Clients SHOULD be tested against protocol compatibility contracts.

---

# Projection Testing

Projection tests SHOULD verify:

* visibility;
* filtering;
* identity recognition;
* localization;
* revisions;
* Lens semantics;
* privacy.

---

# Reconciliation Testing

Clients SHOULD test:

* rejected prediction;
* delayed Event;
* duplicate update;
* out-of-order update;
* missing delta;
* permission change;
* Session resume;
* stale cache.

---

# Accessibility Testing

Client implementations SHOULD test with real accessibility requirements and assistive technologies.

---

# Example: One Observer, Two Clients

Observer:

```text id="cli13"
observer_42
```

Clients:

```text id="cli14"
Web Client
Terminal Client
```

The Web Client renders a graphical village.

The Terminal Client displays:

```text id="cli15"
You are in the village square.
North: Market
East: Workshop
```

Both consume projections from the same Observer context.

An Action submitted by either Client updates authoritative Reality.

Both receive the committed result.

---

# Example: Public Broadcast

A city election produces public Events.

A Broadcast Observer receives a public political Lens.

Ten thousand Audience Clients receive the same projection.

The runtime does not create ten thousand new Player identities.

---

# Example: Hidden Entity

Authoritative Reality contains a concealed Entity.

Observer A lacks perception.

Projection A omits the Entity.

Observer B has detection capability.

Projection B includes:

```text id="cli16"
A concealed figure is near the wall.
```

The graphical and terminal Clients represent the same permitted fact differently.

---

# Example: Client Prediction

A Player requests movement.

The graphical Client immediately begins walking animation.

The runtime rejects the Action because the road became blocked.

The Client reconciles:

* stops animation;
* restores confirmed location;
* displays structured rejection.

The predicted movement never became World Reality.

---

# Example: Offline Market Action

A mobile Client caches an Offer draft while offline.

When reconnected, the Client submits it.

The Market has closed.

The Action is rejected.

The draft remains Client-local unless the user edits or discards it.

---

# Example: Replay Observer

A historian opens a Replay Lens at Event position 40,000.

The Client reconstructs the city as it existed then.

Current Players continue acting in the live World.

Historical playback does not pause or modify current Reality.

---

# Example: Accessibility Client

An audio Client receives structured topology:

```text id="cli17"
current_boundary: village_square

connections:
- direction: north
  destination_known_as: market
- direction: east
  destination_known_as: workshop
```

It generates directional audio and speech.

No visual map is required.

---

# Example: Administrative Client

An administrator observes a failed Crafting Process through an Administrative Lens.

The Client displays:

* Process revision;
* relevant Events;
* reserved materials;
* schedule status;
* causal failure chain.

Any correction still requires an authorized administrative Action.

---

# Example: AI Observer

An AI historian receives public Event projections and generates a narrative summary.

It does not receive private Contracts or hidden identities.

Its narrative is stored as a derived artifact, not Event history.

---

# Normative Requirements

A Nexus Client:

* MUST remain non-authoritative;
* MUST communicate through the Network Protocol;
* MUST submit intentions as Actions or Requests;
* MUST NOT publish authoritative domain Events;
* MUST NOT replace authoritative State;
* MUST distinguish confirmed, pending, predicted, cached, and historical State;
* MUST support reconciliation where prediction is used;
* MUST respect Session and Observer boundaries;
* MUST handle Action rejection;
* MUST handle stale projections;
* MUST remain replaceable without changing World identity;
* MUST not be required for World continuation.

An Observer:

* MUST have explicit context;
* MUST receive only authorized projections;
* MUST remain distinct from Client identity;
* MUST remain distinct from Connection identity;
* MUST not automatically possess Action authority;
* MUST not expand visibility through Lens selection;
* MUST support explicit historical or live context;
* MUST integrate with perception, Knowledge, privacy, and authorization Rules.

A Lens:

* MUST define projection purpose and scope;
* MUST not reveal unauthorized information;
* MUST remain separate from authoritative State;
* MUST not change World Rules;
* MUST produce representations from permitted projections.

A Representation:

* MUST remain non-authoritative;
* MUST preserve exposed semantic meaning;
* MUST not introduce hidden domain facts;
* MUST not be required for Event replay;
* MUST not couple the Runtime to a rendering engine.

Client synchronization:

* MUST use revisions or Event positions where ordering matters;
* MUST detect invalid delta bases;
* MUST support resynchronization;
* MUST not assume cached State is current;
* MUST handle duplicate or delayed messages according to protocol semantics.

Client security:

* MUST treat Server responses according to Session visibility;
* MUST isolate multiple Session contexts;
* MUST protect credentials;
* MUST not depend on Client-side secrecy;
* MUST not infer authority from display state;
* MUST not expose administrative or debugging Lenses without authorization.

The Client and Observer Model SHOULD:

* support multiple Clients per Observer;
* support multiple Observers per Client;
* support textual Clients;
* support graphical Clients;
* support accessibility Clients;
* support AI Clients;
* support replay;
* support Broadcast Observers;
* support Client prediction;
* support local caching;
* support offline draft Actions;
* support localization;
* support alternative sensory representations;
* support versioned projection schemas;
* support Client SDKs;
* support Reference Clients;
* support Observer-level preferences.

The model MAY:

* support VR;
* support AR;
* support Discord;
* support game engines;
* support public streaming;
* support Client extensions;
* support local scripting;
* support companion applications;
* support low-bandwidth representations;
* support embedded Clients;
* support federated observers.

---

# Anti-Patterns

## Client Owns Player State

Maintaining authoritative inventory, position, or Skill only inside the Client.

Why it fails:

Reality disappears with the interface.

---

## Client Equals Observer

Assuming one Client installation represents exactly one perspective.

Why it fails:

Multiple interfaces, broadcasts, replay, and shared contexts become difficult.

---

## Client Equals Player

Using one connection or application instance as persistent Player identity.

Why it fails:

Reconnection and multi-Client use break continuity.

---

## Map Equals World

Using a Client map or scene graph as authoritative topology.

Why it fails:

Representation becomes Reality.

---

## Lens Grants Visibility

Allowing a Player to choose an administrative or hidden-information Lens without authorization.

Why it fails:

Presentation choice becomes privilege escalation.

---

## Full State to Every Client

Sending complete World State and asking Clients to filter locally.

Why it fails:

Privacy and perception boundaries collapse.

---

## Rendering Drives Simulation

Advancing the World through graphical frames.

Why it fails:

The World becomes dependent on one Client.

---

## UI Action Equals Success

Updating authoritative-looking Client State immediately after a button click without marking it pending.

Why it fails:

Intent and fact become indistinguishable.

---

## Prediction Without Reconciliation

Allowing predicted State to persist after authoritative disagreement.

Why it fails:

The Client shows a different World.

---

## Cache as Authority

Submitting cached inventory or balance as current truth.

Why it fails:

Caches are stale and untrusted.

---

## Hidden Action Rules in UI

Allowing only the Client to know which Actions are permitted.

Why it fails:

Other Clients cannot behave consistently.

---

## Graphical-Only Semantics

Encoding important meaning only through color, animation, or screen position.

Why it fails:

Textual, AI, and accessibility Clients cannot perceive the same Reality.

---

## Interface Language Equals World Language

Assuming changing Client language teaches the controlled Entity a language.

Why it fails:

Player usability and Entity Knowledge are confused.

---

## Client-Side Security

Hiding secret values in code or disabled UI controls.

Why it fails:

Untrusted Clients can inspect or modify themselves.

---

## Client Crash Equals Entity Logout

Removing an Entity when one Client stops responding.

Why it fails:

Infrastructure failure becomes World behavior.

---

## Historical View Without Label

Displaying past State as if it were current.

Why it fails:

Observers may make decisions based on false temporal context.

---

## Admin UI Direct Database Edit

Allowing administrators to mutate persistence through interface forms.

Why it fails:

EARST, audit, invariants, and history are bypassed.

---

## Representation-Specific Protocol

Messages such as:

```text id="cli18"
OpenInventoryPanel
PlayAttackAnimation
MoveCameraNorth
```

Why it fails:

The Runtime becomes coupled to one Client.

---

## Observer Without Context

Creating projections without identifying perspective, permissions, or Lens.

Why it fails:

Visibility and meaning become ambiguous.

---

# Architectural Consequences

## One World Supports Many Interfaces

Text, graphics, audio, AI, and future Clients can coexist.

---

## Accessibility Becomes Structural

Alternative representations do not require alternative World Rules.

---

## Clients Can Evolve Independently

Rendering technologies may change without changing the Runtime.

---

## Broadcast Becomes Efficient

Many Clients may consume one Observer projection.

---

## Replay Becomes Natural

Historical Reality is another Observer context.

---

## Security Becomes Projection-Aware

Authorization controls not only Actions but observation.

---

## AI Fits the Same Model

AI receives projections through a Lens and submits Actions like any external agency.

---

## Thin and Thick Clients Can Coexist

Local sophistication does not change authority.

---

## Rendering Performance Cannot Corrupt Reality

Dropped frames and missing assets affect presentation only.

---

## The World Remains Headless

No Client type is required for Runtime operation.

---

# Design Checklist

Before introducing a Client or Observer feature, answer:

1. Is this Client State, Observer State, Player State, Entity State, or World State?

2. Which Observer perceives the information?

3. Which Client presents it?

4. Which Lens applies?

5. Which authorization scope permits the projection?

6. Which perception and Knowledge rules apply?

7. Is the information current, historical, predicted, pending, or cached?

8. Which revision or Event position supports it?

9. Is the representation textual, graphical, audio, structured, or another form?

10. Does the representation preserve semantic meaning?

11. Could another Client represent the same projection?

12. Is a Client concern leaking into the Runtime?

13. Is a rendering choice affecting domain validation?

14. Is hidden data being sent unnecessarily?

15. Can multiple Clients share this Observer?

16. Can one Client host multiple Observers safely?

17. What happens when the Connection fails?

18. What happens when the Client crashes?

19. How is synchronization restored?

20. Is optimistic presentation clearly separated from confirmed State?

21. How does reconciliation occur?

22. What happens if a delta base is missing?

23. Does accessibility require more semantic projection data?

24. Are interface language and World language being confused?

25. Is historical State clearly identified?

26. Does the Client attempt to submit Events or final State?

27. Can the World continue with no Clients connected?

28. Does the feature preserve the Twelve Laws of Nexus?

---

# Relationship with EARST

EARST means Entity, Action, Resolution, State, and Time (`adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md`).

Event is not a separate EARST letter. Accepted Events are produced by Resolution and materialized into State through Reducers.

Clients and Observers exist outside the authoritative EARST transition boundary.

```text id="cli19"
Observer
    perceives permitted projection

Client
    represents that projection

Entity
    is selected as World Actor

Action
    is submitted through interaction

Resolution
    evaluates authorization and domain validity

Event
    is produced by the Runtime

State
    becomes the new Reality

Time
    orders the change

Client
    receives and represents the result
```

Clients provide input to EARST.

They do not participate in authoritative State mutation.

Observers receive the consequences of EARST.

They do not define those consequences.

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
* `014_PERSISTENCE.md`
* `015_AI.md`

This document establishes the foundation for:

* `017_SECURITY.md`
* `018_TESTING.md`
* `019_ROADMAP.md`

---

# Final Statement

The World is not a screen.

It is not a map.

It is not a scene graph.

It is not a terminal description.

It is not an AI context window.

These are representations.

A Client is a tool.

An Observer is a perspective.

A Lens selects meaning.

A Projection limits perception.

A Representation makes perception usable.

Clients may connect.

Clients may disconnect.

Clients may render Reality as text, sound, graphics, data, or narrative.

None of them owns Reality.

Nexus remains headless because the World exists before every interface and continues after every interface disappears.

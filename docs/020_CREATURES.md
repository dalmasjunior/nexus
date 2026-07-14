# Nexus Creature Model

> **"Creatures are Entities. Controllers propose Actions. Only the runtime may change Reality."**

---

* Project: Nexus
* Document: 020_CREATURES
* Status: Draft
* Version: 1.0
* Last Updated: 2026-07-14

---

# Abstract

This document defines the conceptual Creature Model of the Nexus Runtime.

A creature is not a privileged Actor.

A creature is not a subclass of Player.

A creature is not permission to mutate World State.

Within Nexus, a materialized creature is an Entity whose agency is supplied by a replaceable Controller.

The Controller may decide intentions and request Actions.

Only the runtime may validate Actions, produce Events, and materialize State through Reducers.

For Horizon III, creatures are intentionally simple deterministic NPCs.

They exist to make Living World playable and to validate the runtime under real interaction load:

* encounter;
* detection;
* pursuit;
* attack;
* damage;
* death;
* loot;
* respawn;
* relevance-driven suspension.

This simplicity is deliberate.

Horizon III does not aim to simulate life.

It aims to prove that Nexus can execute a playable world with Entities not controlled by Players.

That foundation MUST remain compatible with later stages in which creatures become more persistent, autonomous, and living.

---

# Scope

This document defines:

* the distinction between Creature, Entity, NPC, and Controller;
* Controller authority boundaries;
* the Horizon III minimum creature model;
* basic hostile Controller states;
* minimum Actions and Events for creatures;
* spawn and respawn semantics;
* identity rules on death and respawn;
* relevance and activation;
* the absence of a global per-creature tick contract;
* initial perception and movement abstractions;
* leash and pursuit limits;
* persistence expectations;
* determinism requirements;
* computational budgets;
* observability;
* Horizon III acceptance criteria;
* expected tests;
* evolutionary stages C0 through C6;
* compatibility between stages;
* spatial mapping dependencies;
* constitutional invariants for creatures.

This document does not define:

* the definitive World spatial mapping model;
* advanced ecology;
* generative AI decision algorithms;
* combat balance tables;
* client rendering or animation;
* database schemas;
* network serialization formats;
* authentication;
* Player account systems;
* pathfinding implementation details;
* specific Living World content catalogs.

Those concerns are addressed in other documents or later revisions.

---

# Core Position

Every materialized creature is an Entity.

```text
Creature ⊆ Entity
```

Every creature is an Entity.

Not every Entity is a creature.

Creatures use the same foundational pipeline as other Entities:

```text
Action
→ Resolution
→ Event or Rejection
→ Reducer
→ State
```

Creatures MUST NOT possess special authority to mutate World State directly.

---

# Creature Is Not Synonymous with NPC

`Creature` describes the nature of the Entity.

`NPC` describes a current form of control.

```text
Creature Entity
        +
Controller
```

In Horizon III, creatures are controlled by:

```text
BasicNpcController
```

In later stages, the same creature MAY use:

```text
TacticalNpcController
BehaviorTreeController
EcologicalController
ScriptedController
AIController
PlayerController
```

Replacing the Controller MUST NOT require changes to creature identity, combat fundamentals, movement authority, or core State ownership.

> The creature is not structurally dumb. Its initial Controller is simple.

---

# Controllers Propose Actions

A Controller MUST NOT directly alter:

* position;
* health;
* target;
* inventory;
* combat state;
* World State.

A Controller MAY only decide which Action SHOULD be requested.

```text
BasicNpcController
        ↓
Action Proposal
        ↓
Runtime Resolution
        ↓
Event or Rejection
        ↓
Reducer
        ↓
World State
```

Example:

```text
Controller decides to attack
→ AttackAction requested
→ Runtime validates range and cooldown
→ AttackResolved emitted
→ DamageApplied emitted
→ Reducer updates health
```

Behavior and Reality remain independent.

---

# Horizon III Objectives

Horizon III MUST deliver the first playable creature slice.

An initial creature MUST be able to:

1. be created in a configured area;
2. remain idle or move simply;
3. detect a Player-controlled Entity within range;
4. select a valid target;
5. pursue the target;
6. attack when in range;
7. respect attack cooldown;
8. receive damage;
9. die;
10. generate a simple reward;
11. be removed or remain as a temporary body;
12. reappear according to a configured policy;
13. suspend processing when not relevant.

Horizon III SHOULD prioritize:

```text
predictability
testability
low computational cost
determinism
observability
playability
```

---

# Horizon III Non-Goals

The following are out of scope for the initial Horizon III creature slice:

* hunger;
* thirst;
* sleep;
* aging;
* reproduction;
* genetics;
* disease;
* emotions;
* personality;
* social relationships;
* episodic memory;
* learning;
* language;
* advanced tactical cooperation;
* migration;
* food chains;
* persistent ecosystems;
* perception by sight, hearing, or smell;
* generative AI;
* LLM-produced decisions;
* individual simulation of distant populations;
* detailed anatomy;
* daily routines;
* autonomous NPC economies.

Those capabilities MAY be added later through new components and Controllers.

---

# Minimum Creature Model

A Horizon III creature SHOULD retain only State required for gameplay.

```text
CreatureState
- entityId
- creatureDefinitionId
- position
- spawnOrigin
- health
- lifecycleState
- controllerState
- currentTargetId?
- lastAttackAt?
- createdAt
```

Shared or fixed properties SHOULD remain in the creature definition.

```text
CreatureDefinition
- definitionId
- maximumHealth
- movementSpeed
- detectionRange
- attackRange
- attackCooldown
- attackDamage
- maximumPursuitDistance
- respawnDelay
- lootDefinition?
- controllerDefinition
```

Conceptual example:

```yaml
definitionId: creature:wolf

maximumHealth: 30
movementSpeed: 3.0

detectionRange: 10.0
attackRange: 1.5
attackCooldown: 2s
attackDamage: 5

maximumPursuitDistance: 25.0
respawnDelay: 30s

controllerDefinition:
  type: basic-hostile
```

The definition describes the creature type.

The State represents one materialized individual.

---

# Basic Hostile Controller

The initial Controller MUST be a deterministic state machine.

```text
Idle
  ↓
Roaming
  ↓ target detected
Chasing
  ↓ target in range
Attacking
  ↓ target outside range
Chasing
  ↓ target lost or leash exceeded
Returning
  ↓ spawn reached
Idle
```

Death interrupts any active state:

```text
Any Active State
  ↓ health <= 0
Dead
```

Minimum states:

```text
Idle
Roaming
Chasing
Attacking
Returning
Dead
```

The first vertical slice MAY omit `Roaming`:

```text
Idle
→ Chasing
→ Attacking
→ Returning
→ Idle
```

That reduction is acceptable when it preserves the gameplay loop and testability.

---

# Controller State Semantics

## Idle

The creature has no target and is not performing relevant displacement.

It MAY:

* await a spatial signal;
* evaluate targets at low frequency;
* remain fully suspended when the area is inactive.

## Roaming

The creature performs limited movement around its origin.

Initial roaming MUST NOT require complex planning.

It MAY use:

* predefined points;
* a random destination within the allowed area;
* pauses between displacements;
* simple movement toward a destination.

## Chasing

The creature has a valid target and attempts to approach.

The Controller MUST:

* verify that the target remains valid;
* request movement toward the target;
* respect the maximum pursuit distance;
* transition to `Attacking` when in range;
* return to origin when the target is lost.

## Attacking

The creature is within attack range.

The Controller MUST:

* respect cooldown;
* request `AttackAction`;
* return to `Chasing` if the target moves out of range;
* abandon the target if it becomes invalid.

Damage application belongs to combat Resolution, not to the Controller.

## Returning

The creature lost its target or exceeded its pursuit limit.

It MUST return to its origin or designated area.

The initial implementation MAY suppress immediate reacquisition of new targets during return to avoid unstable loops.

On reaching origin:

```text
Returning → Idle
```

## Dead

A dead creature MUST NOT:

* move;
* attack;
* acquire targets;
* execute active behavior.

Death MAY initiate:

* reward generation;
* temporary body persistence;
* despawn;
* respawn scheduling.

---

# Minimum Actions

The initial system MUST support Actions equivalent to:

```text
MoveAction
AttackAction
ApplyDamageAction
SpawnCreatureAction
DespawnCreatureAction
GenerateLootAction
```

Depending on the final combat architecture, `ApplyDamageAction` MAY be an internal consequence of validated `AttackAction` rather than an independent Action.

Controllers normally SHOULD produce only:

```text
MoveAction
AttackAction
```

Spawn, damage, death, loot, and despawn remain World system responsibilities.

---

# Minimum Events

Expected domain Events include:

```text
CreatureSpawned
EntityMoved
AttackResolved
DamageApplied
CreatureDied
LootGenerated
CreatureDespawned
CreatureRespawnScheduled
```

Additional Events MAY exist when they represent relevant World facts:

```text
CreatureRespawned
CreatureBodyRemoved
CreatureReturnedToOrigin
```

Internal Controller transitions NEED NOT be durable Events.

Examples that MAY remain operational:

```text
Idle → Chasing
Chasing → Attacking
Attacking → Returning
```

Those transitions MAY appear in logs and metrics without permanently entering World history.

> Persisted Events MUST represent relevant Reality facts, not every internal detail of a decision algorithm.

---

# Spawn and Respawn

In Horizon III, creatures originate from spawn areas or spawn definitions.

```text
SpawnZone
- spawnZoneId
- creatureDefinitionId
- maximumAlive
- maximumActive
- respawnDelay
- activationPolicy
- spatialDefinition
```

Example:

```yaml
spawnZoneId: zone:northern-forest:wolves
creatureDefinitionId: creature:wolf

maximumAlive: 8
maximumActive: 6
respawnDelay: 30s
```

Exact spatial definition belongs to the World mapping document.

The Creature Model MUST NOT prematurely assume:

* square grids;
* hexagonal grids;
* continuous coordinates;
* chunks;
* tiles;
* polygonal regions;
* two-dimensional or three-dimensional Worlds.

It MUST depend only on spatial abstractions.

---

# Identity and Respawn

A materialized creature receives an `entityId`.

On death, that identity represents the individual that died.

Default Horizon III respawn MUST create a new creature:

```text
CreatureDied(entity-123)
...
CreatureSpawned(entity-456)
```

`entity-456` is not the resurrection of `entity-123`.

This preserves clear semantics:

* death ends that individual;
* respawn creates another individual of the same definition;
* future resurrection MUST be an explicit operation.

The system MAY retain a common reference to the same `SpawnZone`.

It MUST NOT silently reuse the previous identity.

---

# Relevance and Activation

Creatures MUST NOT execute continuous behavior merely because they exist.

Suggested operational execution states:

```text
Dormant
Passive
Active
CombatActive
```

These states are operational and NEED NOT be durable World facts.

## Dormant

* no periodic processing;
* awakened by Event, schedule, or relevance change;
* used when no interaction can occur.

## Passive

* low evaluation frequency;
* creature is materialized but far from immediate interaction;
* MAY perform simple roaming.

## Active

* creature near Players or relevant Events;
* perception and movement evaluated more frequently.

## CombatActive

* creature directly involved in combat;
* receives higher computational priority;
* decisions follow combat cooldowns and rules.

Frequencies MUST be configurable and measured empirically.

Initial non-normative example:

```text
Dormant: no periodic evaluation
Passive: 1 evaluation every 1–3 seconds
Active: 2–4 evaluations per second
CombatActive: driven by cooldown and Events
```

---

# Absence of Global Tick

The runtime MUST NOT establish this contract:

```text
for every creature:
    creature.tick()
```

Even if it works with few creatures, that model would block World evolution.

Processing MUST be driven by:

```text
Events
schedules
spatial signals
relevance changes
cooldowns
computational budgets
```

Examples:

```text
PlayerEnteredRelevantArea
TargetEnteredDetectionRange
AttackCooldownExpired
CreatureLostTarget
RespawnScheduleReached
```

Clients MAY interpolate movement and animation.

The server NEED NOT make a complete decision every frame.

---

# Initial Perception

Horizon III perception is intentionally simple.

Basic question:

```text
Is there a valid target within detectionRange?
```

Initial selection criterion:

```text
nearest valid Player-controlled Entity
```

Initial perception NEED NOT consider:

* facing direction;
* lighting;
* visual obstacles;
* sound;
* smell;
* stealth;
* relative threat;
* tactical priority;
* target history.

The Controller depends on an abstract interface:

```text
SpatialQueryPort
- findValidTargets(origin, range, filters)
- distanceBetween(source, target)
- canReach(source, destination)
```

Concrete implementation belongs to World mapping.

---

# Initial Movement

The Creature Model MUST NOT define how the World is mapped.

It MUST request movement through an abstraction:

```text
MovementPort
- requestMove(entityId, destination)
- stopMovement(entityId)
- requestReturn(entityId, origin)
```

Horizon III MAY begin with:

* direct movement;
* simple navigation points;
* predefined routes;
* return to origin;
* abandonment when no path exists;
* pursuit limits.

Advanced pathfinding, hierarchical navigation, and collective coordination belong to later evolution.

---

# Leash and Pursuit Limits

Every initial hostile creature MUST have a limited area of operation.

```text
if distanceFromOrigin > maximumPursuitDistance:
    releaseTarget()
    transitionTo(Returning)
```

The leash prevents creatures from:

* crossing the World behind Players;
* permanently abandoning their areas;
* creating unpredictable navigation cost;
* interfering with unrelated regions;
* remaining active indefinitely.

Later stages MAY permit leashless creatures.

That is not part of Horizon III.

---

# Persistence

Horizon III MUST persist relevant facts, not high-frequency updates.

Persistable facts include:

* creation;
* position when continuity requires it;
* damage;
* death;
* reward generation;
* despawn;
* respawn scheduling;
* other relevant World changes.

The following MUST NOT each produce an individually persisted Event:

* every Controller evaluation;
* every spatial query;
* every movement frame;
* every cooldown decrement;
* every operational transition without external impact.

Internal Controller State MAY be kept in an operational snapshot:

```text
controllerState
currentTargetId
lastAttackAt
currentDestination
```

That State MUST be reconstructible, discardable, or restartable without violating historical World facts.

---

# Determinism

Given the same inputs and the same State, the basic Controller MUST produce the same decision.

```text
decision = controller.evaluate(
    creatureState,
    perceivedState,
    worldTime,
    configuration
)
```

If randomness is required for roaming or equivalent selection, it MUST use a controlled source:

```text
DeterministicRandomPort
```

This enables:

* reproducible tests;
* replay;
* debugging;
* version comparison;
* fault investigation;
* automated simulations.

---

# Computational Budget

Each active area SHOULD support limits such as:

```text
SimulationBudget
- maximumMaterializedCreatures
- maximumActiveCreatures
- maximumCombatCreatures
- maximumControllerEvaluationsPerSecond
- maximumPathRequestsPerSecond
- maximumSpawnOperationsPerInterval
```

When the budget approaches its limit, the runtime MAY:

* reduce passive creature frequency;
* suspend roaming;
* limit new materializations;
* defer respawns;
* share navigation results;
* prioritize creatures in combat;
* make distant creatures dormant.

The runtime MUST NOT degrade:

* Action validation;
* damage application;
* death;
* State consistency;
* server authority.

Behavioral precision MAY be reduced.

World integrity MUST NOT.

---

# Observability

Horizon III MUST measure at least:

```text
creatures_materialized
creatures_dormant
creatures_active
creatures_in_combat
controller_evaluations_per_second
spatial_queries_per_second
movement_requests_per_second
attack_requests_per_second
spawn_operations
despawn_operations
average_controller_duration
average_spatial_query_duration
```

Logs SHOULD correlate by:

```text
entityId
creatureDefinitionId
spawnZoneId
targetEntityId
actionId
eventId
```

These metrics define real population limits, not theoretical estimates.

---

# Horizon III Acceptance Criteria

The creature system is functionally complete for Horizon III when the following scenario can execute deterministically and under test:

1. A zone loads with a creature definition.
2. The runtime respects the maximum alive creature limit.
3. A creature is materialized.
4. The creature remains idle or performs simple roaming.
5. A Player-controlled Entity enters detection range.
6. The creature selects that Entity as target.
7. The creature requests movement toward the target.
8. On entering range, it requests an attack.
9. The runtime validates range and cooldown.
10. The attack produces damage.
11. The Player-controlled Entity can damage the creature.
12. The creature dies when health reaches the defined limit.
13. Death prevents further normal Actions.
14. A simple reward MAY be generated.
15. The creature is removed according to configured policy.
16. Respawn is scheduled.
17. A new creature is created after the delay.
18. Without Players or relevant Events, area processing is reduced or suspended.
19. All relevant facts are observable through Events, logs, and metrics.
20. The scenario is reproducible in automated tests.

---

# Expected Tests

## Unit Tests

* nearest valid target acquisition;
* target loss;
* state transitions;
* cooldown respect;
* leash activation;
* return to origin;
* Action prevention after death;
* decision determinism;
* creature definition validation.

## Integration Tests

* Controller → Action;
* Action → Resolution;
* Resolution → Event;
* Event → Reducer;
* movement;
* combat;
* damage;
* death;
* loot;
* despawn;
* respawn.

## Load Tests

* hundreds of materialized creatures;
* varying dormant-to-active ratios;
* multiple Players entering a zone;
* simultaneous target acquisition;
* multi-creature combat;
* spatial index pressure;
* scheduler pressure;
* concurrent respawns.

## Stability Tests

* target disconnect during chase;
* target death during attack;
* unavailable path;
* creature removed during pending Action;
* zone unload during cooldown;
* duplicate Event;
* runtime restart;
* snapshot restoration.

---

# Evolutionary Stages

Creature evolution is defined by stages independent of the general roadmap numbering.

## C0 — Architectural Foundation

Objective:

```text
Allow runtime-controlled Entities.
```

Capabilities:

* non-Player Actor;
* replaceable Controller;
* internal Actions;
* scheduling;
* dormant State;
* spatial abstractions;
* computational budget.

This stage is a prerequisite for Horizon III creature gameplay.

## C1 — Deterministic Playable NPC

**Correspondence:** Horizon III

Objective:

```text
Deliver simple, predictable, testable monsters.
```

Capabilities:

* spawn zones;
* idle;
* optional roaming;
* distance detection;
* pursuit;
* attack;
* cooldown;
* leash;
* return;
* damage;
* death;
* simple loot;
* despawn;
* respawn;
* adaptive activation;
* performance metrics.

At this stage, creatures exist primarily as gameplay mechanisms.

## C2 — Expanded Combat Behavior

Objective:

```text
Create tactical variety without introducing simulated life.
```

Possible capabilities:

* combat archetypes;
* ranged attacks;
* abilities;
* flee;
* defense;
* patrols;
* creature assistance;
* threat-based target selection;
* simple groups;
* bosses;
* combat phases;
* resistances and vulnerabilities;
* deterministic behavior trees.

Creatures remain gameplay-oriented NPCs.

## C3 — Persistent Individuals

Objective:

```text
Allow some creatures to acquire individual continuity.
```

Possible capabilities:

* names;
* persistent inventory;
* persistent wounds;
* domestication;
* bonds with Players;
* individual history;
* promotion from common to persistent creature;
* singular creatures;
* simple associative memory;
* temporary absence without identity loss.

Most creatures MAY still remain ephemeral.

## C4 — Populations and Cohorts

Objective:

```text
Represent non-materialized creatures without simulating every individual.
```

Possible capabilities:

* regional population State;
* cohorts;
* deterministic materialization;
* dematerialization;
* migration;
* population recovery;
* aggregate mortality;
* age and condition distribution;
* population-resource interaction.

At this stage, artificial respawn MAY begin to be replaced by population continuity.

## C5 — Living Creatures

Objective:

```text
Transform NPCs into autonomous World participants.
```

Possible capabilities:

* needs;
* sleep;
* feeding;
* growth;
* aging;
* reproduction;
* territory;
* social relationships;
* hierarchy;
* memory;
* limited learning;
* habits;
* environmental response;
* ecology;
* persistent consequences.

The creature ceases to exist only for the Player and exists within the World.

## C6 — Adaptive Intelligence

Objective:

```text
Add advanced decision mechanisms without transferring World authority.
```

Possible capabilities:

* planning;
* long-term goals;
* personality;
* language;
* negotiation;
* narrative memory;
* behavioral adaptation;
* model-based Controllers;
* generative AI;
* contextual intention creation.

Even at this stage:

```text
AI proposes intent
→ runtime creates or validates Action
→ Event or Rejection
→ Reducer
→ State
```

AI MUST NEVER mutate State directly.

---

# Compatibility Between Stages

Each stage MUST extend the previous one without invalidating its laws.

A C5 creature MAY still use a C1 Controller when necessary.

Examples:

```text
Complex creature enters combat
→ uses deterministic combat behavior
```

```text
Server under pressure
→ temporarily reduces advanced decision frequency
```

```text
Area without Observers
→ ordinary individuals return to aggregated population State
```

Evolution does not mean every creature MUST always use the maximum simulation level.

> Complexity is an available capability, not a universal obligation.

---

# World Mapping Dependencies

This document does not define the definitive spatial model.

The creature system requires only these conceptual contracts:

```text
Position
SpatialArea
SpatialQueryPort
MovementPort
NavigationPort
RelevanceSignal
```

A future World mapping document SHOULD define:

* how positions are represented;
* how the World is partitioned;
* how distances are calculated;
* how areas are activated;
* how neighborhood is determined;
* how obstacles are represented;
* how movement is validated;
* how pathfinding works;
* how regions are loaded and unloaded;
* how creatures receive relevance signals;
* how spawn zones associate with space.

The Creature Model MUST NOT depend on a specific spatial implementation.

---

# Invariants

The following rules MUST remain true across all stages:

1. Materialized creatures are Entities.
2. Control is separated from creature identity.
3. Controllers propose Actions; they do not mutate State.
4. Every relevant change passes through runtime laws.
5. Dead creatures do not execute normal Actions.
6. Respawn does not silently reuse the previous identity.
7. There is no obligation of a global tick per creature.
8. Computational complexity MUST follow relevance.
9. World integrity has priority over behavioral sophistication.
10. Future AI receives no direct authority over State.
11. The spatial model remains an abstract dependency.
12. The first implementation MUST be testable without external AI.

---

# Normative Requirements

A Nexus implementation of the Creature Model MUST:

* represent materialized creatures as Entities;
* separate Controller logic from World authority;
* route creature-caused change through Action, Resolution, Event, and Reducer;
* keep Controllers deterministic under controlled inputs for Horizon III;
* schedule or signal creature processing without requiring a global per-creature tick;
* treat default respawn as creation of a new identity;
* preserve observability for spawn, combat, death, loot, and respawn;
* degrade behavior before degrading World integrity under budget pressure.

A Nexus implementation MUST NOT:

* allow Controllers to mutate authoritative State directly;
* silently reuse a dead creature's `entityId` as respawn;
* require continuous evaluation of all creatures that exist;
* persist every internal Controller transition as World history;
* grant generative AI authority over Reality;
* couple creature identity to a specific spatial grid implementation.

---

# Relationship with EARST

The Creature Model does not add another dimension to EARST.

It defines how non-Player agency participates in the model.

```text
Controller
    proposes intention through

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
    orders schedules, cooldowns, respawn, and consequence
```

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
* `007_PLAYER_MODEL.md`
* `012_EVENTS.md`
* `014_PERSISTENCE.md`
* `015_AI.md`
* `017_SECURITY.md`
* `018_TESTING.md`
* `019_ROADMAP.md`

This document establishes foundations for:

* Living World hostile and non-hostile NPCs;
* later ecological and population models;
* combat systems that remain Controller-agnostic;
* future AI Controllers constrained by runtime authority;
* a future World mapping document that supplies spatial ports.

---

# Final Statement

A creature is not a privileged simulation object.

A creature is an Entity.

Its agency is supplied by a replaceable Controller.

The Controller may decide and request.

Only the runtime may validate, materialize, and remember.

For Horizon III:

> Creatures are low-complexity deterministic NPCs created to validate gameplay, combat, movement, Events, persistence, and performance.

For later stages:

> Intelligence and vitality may grow by extension, never by rewriting the laws that govern creature existence.

```text
Predictable NPC
→ tactical NPC
→ persistent individual
→ population
→ living creature
→ adaptive intelligence
```

Evolution happens by extension, not reconstruction.

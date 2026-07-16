//! Deterministic Reducers for Milestones 1–8.

use std::collections::{BTreeMap, BTreeSet};

use nexus_core::{NexusError, NexusResult, Revision, WorldId};
use nexus_events::{DomainEvent, EventRecord};

use crate::action::TRAVELER_MAX_HEALTH;
use crate::creature::CreatureRecord;
use crate::entity::{EntityKind, EntityRecord};
use crate::knowledge::KnowledgeSource;
use crate::market::{DebtRecord, MarketOfferRecord};
use crate::player::{ControlGrant, PersonaRecord, PlayerRecord};
use crate::reputation::{PrivateReputationNote, ReputationPolicy};
use crate::schedule::{ScheduleKind, ScheduleRecord};
use crate::state::WorldState;
use crate::world::{BoundaryConnection, BoundaryRecord, WorldClock, WorldMetadata};

/// Applies one accepted Event to World State.
#[allow(clippy::too_many_lines)]
pub fn apply_event(state: &mut Option<WorldState>, event: &EventRecord) -> NexusResult<()> {
    match &event.payload {
        DomainEvent::WorldCreated {
            world_id,
            name,
            village_id,
            forest_id,
        } => apply_world_created(state, event, *world_id, name, *village_id, *forest_id),
        DomainEvent::EntityCreated {
            world_id,
            entity_id,
            name,
            boundary_id,
        } => apply_entity_created(state, event, *world_id, *entity_id, name, *boundary_id),
        DomainEvent::EntityMoved {
            world_id,
            entity_id,
            from_boundary_id,
            to_boundary_id,
        } => apply_entity_moved(
            state,
            event,
            *world_id,
            *entity_id,
            *from_boundary_id,
            *to_boundary_id,
        ),
        DomainEvent::SaplingPlanted {
            world_id,
            entity_id,
            name,
            boundary_id,
            schedule_id,
            matures_at,
            completes_schedule_id,
        } => apply_sapling_planted(
            state,
            event,
            *world_id,
            *entity_id,
            name,
            *boundary_id,
            *schedule_id,
            *matures_at,
            *completes_schedule_id,
        ),
        DomainEvent::ForestRegrowthScheduled {
            world_id,
            schedule_id,
            boundary_id,
            sapling_id,
            maturation_schedule_id,
            name,
            due_at,
        } => apply_forest_regrowth_scheduled(
            state,
            event,
            *world_id,
            *schedule_id,
            *boundary_id,
            *sapling_id,
            *maturation_schedule_id,
            name,
            *due_at,
        ),
        DomainEvent::SaplingCut {
            world_id,
            entity_id,
        } => apply_sapling_cut(state, event, *world_id, *entity_id),
        DomainEvent::SaplingMatured {
            world_id,
            entity_id,
            schedule_id,
        } => apply_sapling_matured(state, event, *world_id, *entity_id, *schedule_id),
        DomainEvent::ScheduleVoided {
            world_id,
            schedule_id,
            ..
        } => apply_schedule_voided(state, event, *world_id, *schedule_id),
        DomainEvent::ScheduleCancelled {
            world_id,
            schedule_id,
        } => apply_schedule_cancelled(state, event, *world_id, *schedule_id),
        DomainEvent::WorldTimeAdvanced { world_id, to } => {
            apply_world_time_advanced(state, event, *world_id, *to)
        }
        DomainEvent::PlayerCreated {
            world_id,
            player_id,
            account_id,
            display_name,
        } => apply_player_created(
            state,
            event,
            *world_id,
            *player_id,
            *account_id,
            display_name,
        ),
        DomainEvent::PersonaCreated {
            world_id,
            persona_id,
            player_id,
            name,
        } => apply_persona_created(state, event, *world_id, *persona_id, *player_id, name),
        DomainEvent::EntityControlGranted {
            world_id,
            player_id,
            entity_id,
        } => apply_control_granted(state, event, *world_id, *player_id, *entity_id),
        DomainEvent::EntityControlRevoked {
            world_id,
            player_id,
            entity_id,
        } => apply_control_revoked(state, event, *world_id, *player_id, *entity_id),
        DomainEvent::EntityControlTransferred {
            world_id,
            from_player_id,
            to_player_id,
            entity_id,
        } => apply_control_transferred(
            state,
            event,
            *world_id,
            *from_player_id,
            *to_player_id,
            *entity_id,
        ),
        DomainEvent::HarvestProcessStarted {
            world_id,
            process_id,
            tree_id,
            harvester_id,
            wood_batch_id,
            schedule_id,
            completes_at,
            boundary_id,
        } => apply_harvest_started(
            state,
            event,
            *world_id,
            *process_id,
            *tree_id,
            *harvester_id,
            *wood_batch_id,
            *schedule_id,
            *completes_at,
            *boundary_id,
        ),
        DomainEvent::HarvestProcessCancelled {
            world_id,
            process_id,
            schedule_id,
            ..
        } => apply_harvest_cancelled(state, event, *world_id, *process_id, *schedule_id),
        DomainEvent::TreeHarvested {
            world_id,
            tree_id,
            wood_batch_id,
            harvester_id,
            boundary_id,
            process_id,
            schedule_id,
            ..
        } => apply_tree_harvested(
            state,
            event,
            *world_id,
            *tree_id,
            *wood_batch_id,
            *harvester_id,
            *boundary_id,
            *process_id,
            *schedule_id,
        ),
        DomainEvent::RecipeKnowledgeAcquired {
            world_id,
            entity_id,
            recipe_id,
            source,
        } => apply_recipe_knowledge(state, event, *world_id, *entity_id, recipe_id, source),
        DomainEvent::CraftingProcessStarted {
            world_id,
            process_id,
            recipe_id,
            initiator_id,
            consumed_batch_id,
            shelter_id,
            schedule_id,
            completes_at,
            boundary_id,
        } => apply_crafting_started(
            state,
            event,
            *world_id,
            *process_id,
            recipe_id,
            *initiator_id,
            *consumed_batch_id,
            *shelter_id,
            *schedule_id,
            *completes_at,
            *boundary_id,
        ),
        DomainEvent::CraftingProcessCancelled {
            world_id,
            process_id,
            schedule_id,
            ..
        } => apply_crafting_cancelled(state, event, *world_id, *process_id, *schedule_id),
        DomainEvent::ReputationPolicyRegistered {
            world_id,
            policy_id,
            version,
            context,
            complete_weight,
            cancel_weight,
            debt_default_weight,
        }
        | DomainEvent::ReputationPolicyVersionPublished {
            world_id,
            policy_id,
            version,
            context,
            complete_weight,
            cancel_weight,
            debt_default_weight,
        } => apply_reputation_policy(
            state,
            event,
            *world_id,
            policy_id,
            *version,
            context,
            *complete_weight,
            *cancel_weight,
            *debt_default_weight,
        ),
        DomainEvent::PrivateReputationNoteRecorded {
            world_id,
            note_id,
            author_id,
            subject_id,
            label,
        } => apply_private_note(
            state,
            event,
            *world_id,
            *note_id,
            *author_id,
            *subject_id,
            label,
        ),
        DomainEvent::CraftingProcessCompleted {
            world_id,
            process_id,
            schedule_id,
            shelter_id,
            initiator_id,
            recipe_id,
            boundary_id,
            quality,
            ..
        } => apply_crafting_completed(
            state,
            event,
            *world_id,
            *process_id,
            *schedule_id,
            *shelter_id,
            *initiator_id,
            recipe_id,
            *boundary_id,
            *quality,
        ),
        DomainEvent::OfferCreated {
            world_id,
            offer_id,
            offerer_id,
            offered_batch_id,
            requested_kind,
            boundary_id,
        } => apply_offer_created(
            state,
            event,
            *world_id,
            *offer_id,
            *offerer_id,
            *offered_batch_id,
            requested_kind,
            *boundary_id,
        ),
        DomainEvent::OfferAccepted {
            world_id, offer_id, ..
        }
        | DomainEvent::OfferCancelled { world_id, offer_id } => {
            apply_offer_closed(state, event, *world_id, *offer_id)
        }
        DomainEvent::HoldingTransferred {
            world_id,
            batch_id,
            from_holder_id,
            to_holder_id,
        } => apply_holding_transferred(
            state,
            event,
            *world_id,
            *batch_id,
            *from_holder_id,
            *to_holder_id,
        ),
        DomainEvent::ExchangeCompleted { world_id, .. }
        | DomainEvent::CreatureDied { world_id, .. } => {
            let world = require_world(state, *world_id)?;
            touch(world, event);
            Ok(())
        }
        DomainEvent::DebtCreated {
            world_id,
            debt_id,
            debtor_id,
            creditor_id,
            owed_batch_id,
            schedule_id,
            due_at,
            boundary_id,
        } => apply_debt_created(
            state,
            event,
            *world_id,
            *debt_id,
            *debtor_id,
            *creditor_id,
            *owed_batch_id,
            *schedule_id,
            *due_at,
            *boundary_id,
        ),
        DomainEvent::DebtRepaid {
            world_id,
            debt_id,
            schedule_id,
            ..
        }
        | DomainEvent::DebtDefaulted {
            world_id,
            debt_id,
            schedule_id,
            ..
        } => apply_debt_closed(state, event, *world_id, *debt_id, *schedule_id),
        DomainEvent::CreatureSpawned {
            world_id,
            entity_id,
            definition_id,
            name,
            boundary_id,
            max_health,
            completes_schedule_id,
        } => apply_creature_spawned(
            state,
            event,
            *world_id,
            *entity_id,
            definition_id,
            name,
            *boundary_id,
            *max_health,
            *completes_schedule_id,
        ),
        DomainEvent::AttackResolved {
            world_id,
            attacker_id,
            ..
        } => apply_attack_resolved(state, event, *world_id, *attacker_id),
        DomainEvent::DamageApplied {
            world_id,
            target_id,
            health_after,
            ..
        } => apply_damage_applied(state, event, *world_id, *target_id, *health_after),
        DomainEvent::LootGenerated {
            world_id,
            batch_id,
            name,
            holder_id,
            boundary_id,
            ..
        } => apply_loot_generated(
            state,
            event,
            *world_id,
            *batch_id,
            name,
            *holder_id,
            *boundary_id,
        ),
        DomainEvent::CreatureDespawned {
            world_id,
            entity_id,
        } => apply_creature_despawned(state, event, *world_id, *entity_id),
        DomainEvent::CreatureRespawnScheduled {
            world_id,
            schedule_id,
            definition_id,
            boundary_id,
            entity_id,
            due_at,
        } => apply_creature_respawn_scheduled(
            state,
            event,
            *world_id,
            *schedule_id,
            definition_id,
            *boundary_id,
            *entity_id,
            *due_at,
        ),
    }
}

/// Rebuilds World State from an ordered Event history.
pub fn rebuild_world(events: &[EventRecord]) -> NexusResult<WorldState> {
    let mut state = None;
    for event in events {
        apply_event(&mut state, event)?;
    }
    state.ok_or(NexusError::NotFound("world"))
}

/// Reconstructs World State from a validated Snapshot plus subsequent Events.
pub fn rebuild_from_snapshot(
    snapshot_state: WorldState,
    events_after: &[EventRecord],
) -> NexusResult<WorldState> {
    let mut state = Some(snapshot_state);
    for event in events_after {
        apply_event(&mut state, event)?;
    }
    state.ok_or(NexusError::NotFound("world"))
}

fn apply_world_created(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    name: &str,
    village_id: nexus_core::BoundaryId,
    forest_id: nexus_core::BoundaryId,
) -> NexusResult<()> {
    if state.is_some() {
        return Err(NexusError::Invariant("world already exists"));
    }
    let mut boundaries = BTreeMap::new();
    boundaries.insert(
        village_id,
        BoundaryRecord {
            id: village_id,
            name: "village".into(),
        },
    );
    boundaries.insert(
        forest_id,
        BoundaryRecord {
            id: forest_id,
            name: "forest".into(),
        },
    );
    let mut connections = BTreeSet::new();
    connections.insert(BoundaryConnection::new(village_id, forest_id));
    *state = Some(WorldState {
        metadata: WorldMetadata {
            id: world_id,
            name: name.into(),
        },
        clock: WorldClock {
            time: event.world_time,
        },
        revision: Revision::new(event.stream_revision),
        boundaries,
        connections,
        entities: BTreeMap::new(),
        schedules: BTreeMap::new(),
        players: BTreeMap::new(),
        personas: BTreeMap::new(),
        controls: BTreeMap::new(),
        knowledge: BTreeSet::new(),
        knowledge_source: BTreeMap::new(),
        practice_counts: BTreeMap::new(),
        shelter_quality: BTreeMap::new(),
        holdings: BTreeMap::new(),
        reputation_policies: BTreeMap::new(),
        private_reputation_notes: Vec::new(),
        market_offers: BTreeMap::new(),
        debts: BTreeMap::new(),
        creature_records: BTreeMap::new(),
        health: BTreeMap::new(),
    });
    Ok(())
}

fn apply_entity_created(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    entity_id: nexus_core::EntityId,
    name: &str,
    boundary_id: nexus_core::BoundaryId,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    if world.contains_entity(entity_id) {
        return Err(NexusError::Invariant("duplicate entity identity"));
    }
    if !world.boundaries.contains_key(&boundary_id) {
        return Err(NexusError::Invariant("entity boundary missing"));
    }
    world.entities.insert(
        entity_id,
        EntityRecord::active(entity_id, name, EntityKind::Traveler, boundary_id),
    );
    world.health.insert(entity_id, TRAVELER_MAX_HEALTH);
    touch(world, event);
    Ok(())
}

fn apply_entity_moved(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    entity_id: nexus_core::EntityId,
    from_boundary_id: nexus_core::BoundaryId,
    to_boundary_id: nexus_core::BoundaryId,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    let entity = world
        .entities
        .get_mut(&entity_id)
        .ok_or(NexusError::Invariant("moved entity missing"))?;
    if entity.boundary_id != from_boundary_id {
        return Err(NexusError::Invariant("moved entity source mismatch"));
    }
    if !world.boundaries.contains_key(&to_boundary_id) {
        return Err(NexusError::Invariant("destination boundary missing"));
    }
    entity.boundary_id = to_boundary_id;
    let carried: Vec<_> = world
        .holdings
        .iter()
        .filter_map(|(batch_id, holder)| (*holder == entity_id).then_some(*batch_id))
        .collect();
    for batch_id in carried {
        if let Some(batch) = world.entities.get_mut(&batch_id) {
            batch.boundary_id = to_boundary_id;
        }
    }
    touch(world, event);
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn apply_sapling_planted(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    entity_id: nexus_core::EntityId,
    name: &str,
    boundary_id: nexus_core::BoundaryId,
    schedule_id: nexus_core::ScheduleId,
    matures_at: nexus_core::WorldTime,
    completes_schedule_id: Option<nexus_core::ScheduleId>,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    if world.contains_entity(entity_id) {
        return Err(NexusError::Invariant("duplicate sapling identity"));
    }
    if world.schedules.contains_key(&schedule_id) {
        return Err(NexusError::Invariant("duplicate schedule identity"));
    }
    if let Some(completed) = completes_schedule_id {
        world.schedules.remove(&completed);
    }
    world.entities.insert(
        entity_id,
        EntityRecord::active(entity_id, name, EntityKind::Sapling, boundary_id),
    );
    world.schedules.insert(
        schedule_id,
        ScheduleRecord {
            id: schedule_id,
            due_at: matures_at,
            kind: ScheduleKind::MatureSapling {
                sapling_id: entity_id,
            },
        },
    );
    touch(world, event);
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn apply_forest_regrowth_scheduled(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    schedule_id: nexus_core::ScheduleId,
    boundary_id: nexus_core::BoundaryId,
    sapling_id: nexus_core::EntityId,
    maturation_schedule_id: nexus_core::ScheduleId,
    name: &str,
    due_at: nexus_core::WorldTime,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    if world.schedules.contains_key(&schedule_id) {
        return Err(NexusError::Invariant(
            "duplicate regrowth schedule identity",
        ));
    }
    if world.contains_entity(sapling_id) {
        return Err(NexusError::Invariant(
            "reserved sapling identity already exists",
        ));
    }
    world.schedules.insert(
        schedule_id,
        ScheduleRecord {
            id: schedule_id,
            due_at,
            kind: ScheduleKind::RegrowForest {
                boundary_id,
                sapling_id,
                maturation_schedule_id,
                name: name.into(),
            },
        },
    );
    touch(world, event);
    Ok(())
}

fn apply_sapling_cut(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    entity_id: nexus_core::EntityId,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    let entity = world
        .entities
        .remove(&entity_id)
        .ok_or(NexusError::Invariant("cut sapling missing"))?;
    if entity.kind != EntityKind::Sapling {
        return Err(NexusError::Invariant("cut target is not a sapling"));
    }
    touch(world, event);
    Ok(())
}

fn apply_sapling_matured(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    entity_id: nexus_core::EntityId,
    schedule_id: nexus_core::ScheduleId,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    let entity = world
        .entities
        .get_mut(&entity_id)
        .ok_or(NexusError::Invariant("matured sapling missing"))?;
    if entity.kind != EntityKind::Sapling {
        return Err(NexusError::Invariant("matured entity is not a sapling"));
    }
    entity.kind = EntityKind::Tree;
    world
        .schedules
        .remove(&schedule_id)
        .ok_or(NexusError::Invariant("matured schedule missing"))?;
    touch(world, event);
    Ok(())
}

fn apply_schedule_voided(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    schedule_id: nexus_core::ScheduleId,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    world
        .schedules
        .remove(&schedule_id)
        .ok_or(NexusError::Invariant("voided schedule missing"))?;
    touch(world, event);
    Ok(())
}

fn apply_schedule_cancelled(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    schedule_id: nexus_core::ScheduleId,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    world
        .schedules
        .remove(&schedule_id)
        .ok_or(NexusError::Invariant("cancelled schedule missing"))?;
    touch(world, event);
    Ok(())
}

fn apply_world_time_advanced(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    to: nexus_core::WorldTime,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    if to < world.clock.time {
        return Err(NexusError::Invariant("world time cannot move backwards"));
    }
    world.clock.time = to;
    world.revision = Revision::new(event.stream_revision);
    Ok(())
}

fn apply_player_created(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    player_id: nexus_core::PlayerId,
    account_id: nexus_core::AccountId,
    display_name: &str,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    if world.players.contains_key(&player_id) {
        return Err(NexusError::Invariant("duplicate player identity"));
    }
    world.players.insert(
        player_id,
        PlayerRecord {
            id: player_id,
            account_id,
            display_name: display_name.into(),
        },
    );
    touch(world, event);
    Ok(())
}

fn apply_persona_created(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    persona_id: nexus_core::PersonaId,
    player_id: nexus_core::PlayerId,
    name: &str,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    if !world.players.contains_key(&player_id) {
        return Err(NexusError::Invariant("persona player missing"));
    }
    if world.personas.contains_key(&persona_id) {
        return Err(NexusError::Invariant("duplicate persona identity"));
    }
    world.personas.insert(
        persona_id,
        PersonaRecord {
            id: persona_id,
            player_id,
            name: name.into(),
        },
    );
    touch(world, event);
    Ok(())
}

fn apply_control_granted(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    player_id: nexus_core::PlayerId,
    entity_id: nexus_core::EntityId,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    if !world.players.contains_key(&player_id) {
        return Err(NexusError::Invariant("control player missing"));
    }
    if !world.contains_entity(entity_id) {
        return Err(NexusError::Invariant("control entity missing"));
    }
    world.controls.insert(
        (player_id, entity_id),
        ControlGrant::new(player_id, entity_id),
    );
    touch(world, event);
    Ok(())
}

fn apply_control_revoked(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    player_id: nexus_core::PlayerId,
    entity_id: nexus_core::EntityId,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    world
        .controls
        .remove(&(player_id, entity_id))
        .ok_or(NexusError::Invariant("revoked control missing"))?;
    touch(world, event);
    Ok(())
}

fn apply_control_transferred(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    from_player_id: nexus_core::PlayerId,
    to_player_id: nexus_core::PlayerId,
    entity_id: nexus_core::EntityId,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    if !world.players.contains_key(&to_player_id) {
        return Err(NexusError::Invariant("transfer target player missing"));
    }
    if !world.contains_entity(entity_id) {
        return Err(NexusError::Invariant("transfer entity missing"));
    }
    world
        .controls
        .remove(&(from_player_id, entity_id))
        .ok_or(NexusError::Invariant("transfer source control missing"))?;
    world.controls.insert(
        (to_player_id, entity_id),
        ControlGrant::new(to_player_id, entity_id),
    );
    touch(world, event);
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn apply_harvest_started(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    process_id: nexus_core::EntityId,
    tree_id: nexus_core::EntityId,
    harvester_id: nexus_core::EntityId,
    wood_batch_id: nexus_core::EntityId,
    schedule_id: nexus_core::ScheduleId,
    completes_at: nexus_core::WorldTime,
    boundary_id: nexus_core::BoundaryId,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    if world.contains_entity(process_id) {
        return Err(NexusError::Invariant("duplicate harvest process identity"));
    }
    if world.contains_entity(wood_batch_id) {
        return Err(NexusError::Invariant("reserved wood batch already exists"));
    }
    let Some(tree) = world.entities.get(&tree_id) else {
        return Err(NexusError::Invariant("harvest tree missing"));
    };
    if tree.kind != EntityKind::Tree {
        return Err(NexusError::Invariant("harvest target is not a tree"));
    }
    if !world.contains_entity(harvester_id) {
        return Err(NexusError::Invariant("harvester missing"));
    }
    world.entities.insert(
        process_id,
        EntityRecord::active(
            process_id,
            "harvest",
            EntityKind::HarvestProcess,
            boundary_id,
        ),
    );
    world.schedules.insert(
        schedule_id,
        ScheduleRecord {
            id: schedule_id,
            due_at: completes_at,
            kind: ScheduleKind::CompleteHarvest {
                process_id,
                tree_id,
                harvester_id,
                wood_batch_id,
            },
        },
    );
    touch(world, event);
    Ok(())
}

fn apply_harvest_cancelled(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    process_id: nexus_core::EntityId,
    schedule_id: nexus_core::ScheduleId,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    let process = world
        .entities
        .remove(&process_id)
        .ok_or(NexusError::Invariant("cancelled harvest process missing"))?;
    if process.kind != EntityKind::HarvestProcess {
        return Err(NexusError::Invariant(
            "cancelled entity is not a harvest process",
        ));
    }
    world
        .schedules
        .remove(&schedule_id)
        .ok_or(NexusError::Invariant("cancelled harvest schedule missing"))?;
    touch(world, event);
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn apply_tree_harvested(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    tree_id: nexus_core::EntityId,
    wood_batch_id: nexus_core::EntityId,
    harvester_id: nexus_core::EntityId,
    boundary_id: nexus_core::BoundaryId,
    process_id: Option<nexus_core::EntityId>,
    schedule_id: Option<nexus_core::ScheduleId>,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    if let Some(process_id) = process_id {
        let process = world
            .entities
            .remove(&process_id)
            .ok_or(NexusError::Invariant("completed harvest process missing"))?;
        if process.kind != EntityKind::HarvestProcess {
            return Err(NexusError::Invariant(
                "completed harvest entity is not a harvest process",
            ));
        }
    }
    if let Some(schedule_id) = schedule_id {
        world.schedules.remove(&schedule_id);
    }
    let tree = world
        .entities
        .remove(&tree_id)
        .ok_or(NexusError::Invariant("harvested tree missing"))?;
    if tree.kind != EntityKind::Tree {
        return Err(NexusError::Invariant("harvested entity is not a tree"));
    }
    if !world.contains_entity(harvester_id) {
        return Err(NexusError::Invariant("harvester missing"));
    }
    if world.contains_entity(wood_batch_id) {
        return Err(NexusError::Invariant("duplicate wood batch identity"));
    }
    world.entities.insert(
        wood_batch_id,
        EntityRecord::active(wood_batch_id, "wood", EntityKind::WoodBatch, boundary_id),
    );
    world.holdings.insert(wood_batch_id, harvester_id);
    touch(world, event);
    Ok(())
}

fn apply_recipe_knowledge(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    entity_id: nexus_core::EntityId,
    recipe_id: &str,
    source: &str,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    if !world.contains_entity(entity_id) {
        return Err(NexusError::Invariant("knowledge entity missing"));
    }
    world.knowledge.insert((entity_id, recipe_id.into()));
    world.knowledge_source.insert(
        (entity_id, recipe_id.into()),
        parse_knowledge_source(source),
    );
    touch(world, event);
    Ok(())
}

fn parse_knowledge_source(source: &str) -> KnowledgeSource {
    if let Some(rest) = source.strip_prefix("taught:") {
        if let Ok(id) = rest.parse::<u64>() {
            return KnowledgeSource::Taught {
                teacher_id: nexus_core::EntityId::new(id),
            };
        }
    }
    if let Some(rest) = source.strip_prefix("observed:") {
        if let Ok(id) = rest.parse::<u64>() {
            return KnowledgeSource::Observed {
                process_id: nexus_core::EntityId::new(id),
            };
        }
    }
    KnowledgeSource::Direct
}

#[allow(clippy::too_many_arguments)]
fn apply_crafting_started(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    process_id: nexus_core::EntityId,
    recipe_id: &str,
    initiator_id: nexus_core::EntityId,
    consumed_batch_id: nexus_core::EntityId,
    shelter_id: nexus_core::EntityId,
    schedule_id: nexus_core::ScheduleId,
    completes_at: nexus_core::WorldTime,
    boundary_id: nexus_core::BoundaryId,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    if world.contains_entity(process_id) {
        return Err(NexusError::Invariant("duplicate process identity"));
    }
    if world.contains_entity(shelter_id) {
        return Err(NexusError::Invariant("reserved shelter already exists"));
    }
    if !world.contains_entity(initiator_id) {
        return Err(NexusError::Invariant("process initiator missing"));
    }
    let batch = world
        .entities
        .remove(&consumed_batch_id)
        .ok_or(NexusError::Invariant("consumed batch missing"))?;
    if batch.kind != EntityKind::WoodBatch {
        return Err(NexusError::Invariant("consumed entity is not wood"));
    }
    world
        .holdings
        .remove(&consumed_batch_id)
        .ok_or(NexusError::Invariant("consumed holding missing"))?;
    if world.schedules.contains_key(&schedule_id) {
        return Err(NexusError::Invariant("duplicate process schedule"));
    }
    world.entities.insert(
        process_id,
        EntityRecord::active(
            process_id,
            "shelter-build",
            EntityKind::CraftingProcess,
            boundary_id,
        ),
    );
    world.schedules.insert(
        schedule_id,
        ScheduleRecord {
            id: schedule_id,
            due_at: completes_at,
            kind: ScheduleKind::CompleteCraftingProcess {
                process_id,
                shelter_id,
                initiator_id,
                consumed_batch_id,
                recipe_id: recipe_id.into(),
            },
        },
    );
    touch(world, event);
    Ok(())
}

fn apply_crafting_cancelled(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    process_id: nexus_core::EntityId,
    schedule_id: nexus_core::ScheduleId,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    let process = world
        .entities
        .remove(&process_id)
        .ok_or(NexusError::Invariant("cancelled process missing"))?;
    if process.kind != EntityKind::CraftingProcess {
        return Err(NexusError::Invariant("cancelled entity is not a process"));
    }
    world
        .schedules
        .remove(&schedule_id)
        .ok_or(NexusError::Invariant("cancelled process schedule missing"))?;
    touch(world, event);
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn apply_reputation_policy(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    policy_id: &str,
    version: u32,
    context: &str,
    complete_weight: i32,
    cancel_weight: i32,
    debt_default_weight: i32,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    world.reputation_policies.insert(
        policy_id.into(),
        ReputationPolicy {
            policy_id: policy_id.into(),
            version,
            context: context.into(),
            complete_weight,
            cancel_weight,
            debt_default_weight,
        },
    );
    touch(world, event);
    Ok(())
}

fn apply_private_note(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    note_id: u64,
    author_id: nexus_core::EntityId,
    subject_id: nexus_core::EntityId,
    label: &str,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    world.private_reputation_notes.push(PrivateReputationNote {
        note_id,
        author_id,
        subject_id,
        label: label.into(),
    });
    touch(world, event);
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn apply_crafting_completed(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    process_id: nexus_core::EntityId,
    schedule_id: nexus_core::ScheduleId,
    shelter_id: nexus_core::EntityId,
    initiator_id: nexus_core::EntityId,
    recipe_id: &str,
    boundary_id: nexus_core::BoundaryId,
    quality: u8,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    let process = world
        .entities
        .remove(&process_id)
        .ok_or(NexusError::Invariant("completed process missing"))?;
    if process.kind != EntityKind::CraftingProcess {
        return Err(NexusError::Invariant("completed entity is not a process"));
    }
    world
        .schedules
        .remove(&schedule_id)
        .ok_or(NexusError::Invariant("completed process schedule missing"))?;
    if world.contains_entity(shelter_id) {
        return Err(NexusError::Invariant("duplicate shelter identity"));
    }
    world.entities.insert(
        shelter_id,
        EntityRecord::active(shelter_id, "shelter", EntityKind::Shelter, boundary_id),
    );
    world.shelter_quality.insert(shelter_id, quality);
    let key = (initiator_id, recipe_id.to_owned());
    let count = world.practice_counts.get(&key).copied().unwrap_or(0);
    world.practice_counts.insert(key, count.saturating_add(1));
    touch(world, event);
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn apply_offer_created(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    offer_id: nexus_core::EntityId,
    offerer_id: nexus_core::EntityId,
    offered_batch_id: nexus_core::EntityId,
    requested_kind: &str,
    boundary_id: nexus_core::BoundaryId,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    if world.contains_entity(offer_id) {
        return Err(NexusError::Invariant("duplicate offer identity"));
    }
    world.entities.insert(
        offer_id,
        EntityRecord::active(offer_id, "offer", EntityKind::MarketOffer, boundary_id),
    );
    world.market_offers.insert(
        offer_id,
        MarketOfferRecord {
            offer_id,
            offerer_id,
            offered_batch_id,
            requested_kind: requested_kind.into(),
            boundary_id,
        },
    );
    touch(world, event);
    Ok(())
}

fn apply_offer_closed(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    offer_id: nexus_core::EntityId,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    world
        .entities
        .remove(&offer_id)
        .ok_or(NexusError::Invariant("closed offer entity missing"))?;
    world
        .market_offers
        .remove(&offer_id)
        .ok_or(NexusError::Invariant("closed offer terms missing"))?;
    touch(world, event);
    Ok(())
}

fn apply_holding_transferred(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    batch_id: nexus_core::EntityId,
    from_holder_id: nexus_core::EntityId,
    to_holder_id: nexus_core::EntityId,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    let Some(holder) = world.holdings.get(&batch_id).copied() else {
        return Err(NexusError::Invariant("transferred holding missing"));
    };
    if holder != from_holder_id {
        return Err(NexusError::Invariant("holding transfer from mismatch"));
    }
    let to_boundary = world
        .entities
        .get(&to_holder_id)
        .map(|holder| holder.boundary_id);
    world.holdings.insert(batch_id, to_holder_id);
    if let (Some(boundary_id), Some(batch)) = (to_boundary, world.entities.get_mut(&batch_id)) {
        batch.boundary_id = boundary_id;
    }
    touch(world, event);
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn apply_debt_created(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    debt_id: nexus_core::EntityId,
    debtor_id: nexus_core::EntityId,
    creditor_id: nexus_core::EntityId,
    owed_batch_id: nexus_core::EntityId,
    schedule_id: nexus_core::ScheduleId,
    due_at: nexus_core::WorldTime,
    boundary_id: nexus_core::BoundaryId,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    if world.contains_entity(debt_id) {
        return Err(NexusError::Invariant("duplicate debt identity"));
    }
    world.entities.insert(
        debt_id,
        EntityRecord::active(debt_id, "debt", EntityKind::Debt, boundary_id),
    );
    world.debts.insert(
        debt_id,
        DebtRecord {
            debt_id,
            debtor_id,
            creditor_id,
            owed_batch_id,
            schedule_id,
            boundary_id,
        },
    );
    world.schedules.insert(
        schedule_id,
        ScheduleRecord {
            id: schedule_id,
            due_at,
            kind: ScheduleKind::DebtDue {
                debt_id,
                debtor_id,
                creditor_id,
                owed_batch_id,
            },
        },
    );
    touch(world, event);
    Ok(())
}

fn apply_debt_closed(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    debt_id: nexus_core::EntityId,
    schedule_id: nexus_core::ScheduleId,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    world
        .entities
        .remove(&debt_id)
        .ok_or(NexusError::Invariant("closed debt entity missing"))?;
    world
        .debts
        .remove(&debt_id)
        .ok_or(NexusError::Invariant("closed debt terms missing"))?;
    world.schedules.remove(&schedule_id);
    touch(world, event);
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn apply_creature_spawned(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    entity_id: nexus_core::EntityId,
    definition_id: &str,
    name: &str,
    boundary_id: nexus_core::BoundaryId,
    max_health: u32,
    completes_schedule_id: Option<nexus_core::ScheduleId>,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    if world.contains_entity(entity_id) {
        return Err(NexusError::Invariant("duplicate creature identity"));
    }
    if !world.boundaries.contains_key(&boundary_id) {
        return Err(NexusError::Invariant("creature boundary missing"));
    }
    if let Some(completed) = completes_schedule_id {
        world.schedules.remove(&completed);
    }
    world.entities.insert(
        entity_id,
        EntityRecord::active(entity_id, name, EntityKind::Creature, boundary_id),
    );
    world.creature_records.insert(
        entity_id,
        CreatureRecord {
            entity_id,
            definition_id: definition_id.into(),
            spawn_boundary_id: boundary_id,
            health: max_health,
            max_health,
            last_attack_at: None,
        },
    );
    touch(world, event);
    Ok(())
}

fn apply_attack_resolved(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    attacker_id: nexus_core::EntityId,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    if let Some(creature) = world.creature_records.get_mut(&attacker_id) {
        creature.last_attack_at = Some(event.world_time);
    }
    touch(world, event);
    Ok(())
}

fn apply_damage_applied(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    target_id: nexus_core::EntityId,
    health_after: u32,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    if let Some(creature) = world.creature_records.get_mut(&target_id) {
        creature.health = health_after;
    } else {
        world.health.insert(target_id, health_after);
    }
    touch(world, event);
    Ok(())
}

fn apply_loot_generated(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    batch_id: nexus_core::EntityId,
    name: &str,
    holder_id: nexus_core::EntityId,
    boundary_id: nexus_core::BoundaryId,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    if world.contains_entity(batch_id) {
        return Err(NexusError::Invariant("duplicate loot identity"));
    }
    if !world.contains_entity(holder_id) {
        return Err(NexusError::Invariant("loot holder missing"));
    }
    world.entities.insert(
        batch_id,
        EntityRecord::active(batch_id, name, EntityKind::WoodBatch, boundary_id),
    );
    world.holdings.insert(batch_id, holder_id);
    touch(world, event);
    Ok(())
}

fn apply_creature_despawned(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    entity_id: nexus_core::EntityId,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    world
        .entities
        .remove(&entity_id)
        .ok_or(NexusError::Invariant("despawned creature missing"))?;
    world
        .creature_records
        .remove(&entity_id)
        .ok_or(NexusError::Invariant("despawned creature record missing"))?;
    touch(world, event);
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn apply_creature_respawn_scheduled(
    state: &mut Option<WorldState>,
    event: &EventRecord,
    world_id: WorldId,
    schedule_id: nexus_core::ScheduleId,
    definition_id: &str,
    boundary_id: nexus_core::BoundaryId,
    entity_id: nexus_core::EntityId,
    due_at: nexus_core::WorldTime,
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    if world.schedules.contains_key(&schedule_id) {
        return Err(NexusError::Invariant("duplicate respawn schedule"));
    }
    world.schedules.insert(
        schedule_id,
        ScheduleRecord {
            id: schedule_id,
            due_at,
            kind: ScheduleKind::CreatureRespawn {
                definition_id: definition_id.into(),
                boundary_id,
                entity_id,
            },
        },
    );
    touch(world, event);
    Ok(())
}

fn require_world(
    state: &mut Option<WorldState>,
    world_id: WorldId,
) -> NexusResult<&mut WorldState> {
    let world = state
        .as_mut()
        .ok_or(NexusError::Invariant("world missing for event"))?;
    if world.world_id() != world_id {
        return Err(NexusError::Invariant("event world mismatch"));
    }
    Ok(world)
}

fn touch(world: &mut WorldState, event: &EventRecord) {
    world.clock.observe(event.world_time);
    world.revision = Revision::new(event.stream_revision);
}

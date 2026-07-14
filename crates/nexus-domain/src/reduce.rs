//! Deterministic Reducers for Milestones 1–8.

use std::collections::{BTreeMap, BTreeSet};

use nexus_core::{NexusError, NexusResult, Revision, WorldId};
use nexus_events::{DomainEvent, EventRecord};

use crate::entity::{EntityKind, EntityRecord};
use crate::player::{ControlGrant, PersonaRecord, PlayerRecord};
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
        } => apply_sapling_planted(
            state,
            event,
            *world_id,
            *entity_id,
            name,
            *boundary_id,
            *schedule_id,
            *matures_at,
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
) -> NexusResult<()> {
    let world = require_world(state, world_id)?;
    if world.contains_entity(entity_id) {
        return Err(NexusError::Invariant("duplicate sapling identity"));
    }
    if world.schedules.contains_key(&schedule_id) {
        return Err(NexusError::Invariant("duplicate schedule identity"));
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

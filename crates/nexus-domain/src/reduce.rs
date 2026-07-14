//! Deterministic Reducers for Milestones 1–3.

use std::collections::{BTreeMap, BTreeSet};

use nexus_core::{NexusError, NexusResult, Revision, WorldId};
use nexus_events::{DomainEvent, EventRecord};

use crate::entity::{EntityKind, EntityRecord};
use crate::schedule::{ScheduleKind, ScheduleRecord};
use crate::state::WorldState;
use crate::world::{BoundaryConnection, BoundaryRecord, WorldClock, WorldMetadata};

/// Applies one accepted Event to World State.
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

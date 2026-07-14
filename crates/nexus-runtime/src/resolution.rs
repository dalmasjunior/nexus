//! EARST Resolution for Milestones 1–3.

use std::collections::HashMap;

use nexus_core::{
    ActionId, BoundaryId, EntityId, EventId, NexusResult, Revision, ScheduleId, StreamId, WorldId,
    WorldTime,
};
use nexus_domain::{
    Action, EntityKind, SAPLING_MATURATION_DELAY, ScheduleKind, WorldState, apply_event,
    rebuild_world,
};
use nexus_events::{DomainEvent, EventRecord, EventStore};
use tracing::{info, instrument};

use crate::result::{AcceptedAction, ActionResult};

/// In-process authoritative runtime for one World stream.
#[derive(Debug)]
pub struct Runtime {
    store: EventStore,
    state: Option<WorldState>,
    next_event_id: u64,
    next_world_id: u64,
    next_boundary_id: u64,
    next_entity_id: u64,
    next_schedule_id: u64,
    next_action_id: u64,
    action_results: HashMap<ActionId, ActionResult>,
}

impl Runtime {
    /// Creates an empty runtime with no World.
    #[must_use]
    pub fn new() -> Self {
        Self {
            store: EventStore::new(StreamId::new(1)),
            state: None,
            next_event_id: 1,
            next_world_id: 1,
            next_boundary_id: 1,
            next_entity_id: 1,
            next_schedule_id: 1,
            next_action_id: 1,
            action_results: HashMap::new(),
        }
    }

    /// Boots a playable World with traveler, forest sapling, and maturation schedule.
    pub fn bootstrap_playable(world_name: &str, entity_name: &str) -> NexusResult<Self> {
        let mut runtime = Self::new();
        runtime.submit(Action::CreateWorld {
            action_id: ActionId::new(1),
            name: world_name.into(),
        })?;
        runtime.submit(Action::CreateEntity {
            action_id: ActionId::new(2),
            name: entity_name.into(),
        })?;
        runtime.submit(Action::PlantSapling {
            action_id: ActionId::new(3),
            name: "oak-sapling".into(),
        })?;
        Ok(runtime)
    }

    /// Returns the current World identity, if created.
    #[must_use]
    pub fn world_id(&self) -> Option<WorldId> {
        self.state.as_ref().map(WorldState::world_id)
    }

    /// Returns the current World name, if created.
    #[must_use]
    pub fn world_name(&self) -> Option<&str> {
        self.state
            .as_ref()
            .map(|state| state.metadata.name.as_str())
    }

    /// Returns the materialized State.
    #[must_use]
    pub const fn state(&self) -> Option<&WorldState> {
        self.state.as_ref()
    }

    /// Returns the authoritative Event history.
    #[must_use]
    pub fn events(&self) -> &[EventRecord] {
        self.store.events()
    }

    /// Allocates the next Action identity for host/system submissions.
    pub fn next_action_id(&mut self) -> ActionId {
        let value = self.next_action_id;
        self.next_action_id += 1;
        ActionId::new(value)
    }

    /// Advances World Time by one tick and reevaluates due schedules.
    pub fn tick(&mut self) -> NexusResult<ActionResult> {
        let current = self
            .state
            .as_ref()
            .map(|state| state.clock.time)
            .unwrap_or_default();
        let action_id = self.next_action_id();
        self.submit(Action::AdvanceTime {
            action_id,
            target: current.advance(),
        })
    }

    /// Rebuilds State from the Event history.
    pub fn rebuild(&self) -> NexusResult<WorldState> {
        rebuild_world(self.store.events())
    }

    /// Submits an Action through Resolution.
    #[instrument(skip(self, action), fields(action_id = %action.action_id()))]
    pub fn submit(&mut self, action: Action) -> NexusResult<ActionResult> {
        let action_id = action.action_id();
        if let Some(existing) = self.action_results.get(&action_id) {
            info!(%action_id, "duplicate action short-circuited");
            return Ok(match existing {
                ActionResult::Accepted(accepted) | ActionResult::Duplicate(accepted) => {
                    ActionResult::Duplicate(accepted.clone())
                }
                ActionResult::Rejected { reason } => ActionResult::Rejected { reason },
            });
        }

        if action_id.get() >= self.next_action_id {
            self.next_action_id = action_id.get() + 1;
        }

        let result = self.resolve(action)?;
        self.action_results.insert(action_id, result.clone());
        Ok(result)
    }

    fn resolve(&mut self, action: Action) -> NexusResult<ActionResult> {
        match action {
            Action::CreateWorld { action_id, name } => self.resolve_create_world(action_id, name),
            Action::CreateEntity { action_id, name } => self.resolve_create_entity(action_id, name),
            Action::MoveEntity {
                action_id,
                entity_id,
                to_boundary_id,
                expected_revision,
            } => self.resolve_move_entity(action_id, entity_id, to_boundary_id, expected_revision),
            Action::PlantSapling { action_id, name } => self.resolve_plant_sapling(action_id, name),
            Action::CutSapling {
                action_id,
                entity_id,
            } => self.resolve_cut_sapling(action_id, entity_id),
            Action::AdvanceTime { action_id, target } => {
                self.resolve_advance_time(action_id, target)
            }
        }
    }

    fn resolve_create_world(
        &mut self,
        action_id: ActionId,
        name: String,
    ) -> NexusResult<ActionResult> {
        if name.trim().is_empty() {
            return Ok(ActionResult::Rejected {
                reason: "world name must not be empty",
            });
        }
        if self.state.is_some() {
            return Ok(ActionResult::Rejected {
                reason: "world already exists",
            });
        }

        let world_id = WorldId::new(self.allocate_world_id());
        let village_id = BoundaryId::new(self.allocate_boundary_id());
        let forest_id = BoundaryId::new(self.allocate_boundary_id());
        let payload = DomainEvent::WorldCreated {
            world_id,
            name,
            village_id,
            forest_id,
        };
        let accepted = self.commit(action_id, world_id, payload)?;
        Ok(ActionResult::Accepted(accepted))
    }

    fn resolve_create_entity(
        &mut self,
        action_id: ActionId,
        name: String,
    ) -> NexusResult<ActionResult> {
        if name.trim().is_empty() {
            return Ok(ActionResult::Rejected {
                reason: "entity name must not be empty",
            });
        }
        let Some(world) = self.state.as_ref() else {
            return Ok(ActionResult::Rejected {
                reason: "world does not exist",
            });
        };
        let Some(village) = world.boundary_by_name("village") else {
            return Ok(ActionResult::Rejected {
                reason: "village boundary missing",
            });
        };

        let world_id = world.world_id();
        let boundary_id = village.id;
        let entity_id = EntityId::new(self.allocate_entity_id());
        let payload = DomainEvent::EntityCreated {
            world_id,
            entity_id,
            name,
            boundary_id,
        };
        let accepted = self.commit(action_id, world_id, payload)?;
        Ok(ActionResult::Accepted(accepted))
    }

    fn resolve_move_entity(
        &mut self,
        action_id: ActionId,
        entity_id: EntityId,
        to_boundary_id: BoundaryId,
        expected_revision: Revision,
    ) -> NexusResult<ActionResult> {
        let Some(world) = self.state.as_ref() else {
            return Ok(ActionResult::Rejected {
                reason: "world does not exist",
            });
        };
        if world.revision != expected_revision {
            return Ok(ActionResult::Rejected {
                reason: "stale revision",
            });
        }
        let Some(entity) = world.entities.get(&entity_id) else {
            return Ok(ActionResult::Rejected {
                reason: "entity does not exist",
            });
        };
        if entity.kind != EntityKind::Traveler {
            return Ok(ActionResult::Rejected {
                reason: "entity cannot move",
            });
        }
        if !world.boundaries.contains_key(&to_boundary_id) {
            return Ok(ActionResult::Rejected {
                reason: "destination boundary does not exist",
            });
        }
        if entity.boundary_id == to_boundary_id {
            return Ok(ActionResult::Rejected {
                reason: "entity already at destination",
            });
        }
        if !world.are_connected(entity.boundary_id, to_boundary_id) {
            return Ok(ActionResult::Rejected {
                reason: "boundaries are not connected",
            });
        }

        let world_id = world.world_id();
        let from_boundary_id = entity.boundary_id;
        let payload = DomainEvent::EntityMoved {
            world_id,
            entity_id,
            from_boundary_id,
            to_boundary_id,
        };
        let accepted = self.commit(action_id, world_id, payload)?;
        Ok(ActionResult::Accepted(accepted))
    }

    fn resolve_plant_sapling(
        &mut self,
        action_id: ActionId,
        name: String,
    ) -> NexusResult<ActionResult> {
        if name.trim().is_empty() {
            return Ok(ActionResult::Rejected {
                reason: "sapling name must not be empty",
            });
        }
        let Some(world) = self.state.as_ref() else {
            return Ok(ActionResult::Rejected {
                reason: "world does not exist",
            });
        };
        let Some(forest) = world.boundary_by_name("forest") else {
            return Ok(ActionResult::Rejected {
                reason: "forest boundary missing",
            });
        };

        let world_id = world.world_id();
        let boundary_id = forest.id;
        let entity_id = EntityId::new(self.allocate_entity_id());
        let schedule_id = ScheduleId::new(self.allocate_schedule_id());
        let planted_at = self.next_event_time();
        let matures_at = WorldTime::new(planted_at.get() + SAPLING_MATURATION_DELAY);
        let payload = DomainEvent::SaplingPlanted {
            world_id,
            entity_id,
            name,
            boundary_id,
            schedule_id,
            matures_at,
        };
        let accepted = self.commit_at(action_id, world_id, payload, planted_at)?;
        Ok(ActionResult::Accepted(accepted))
    }

    fn resolve_cut_sapling(
        &mut self,
        action_id: ActionId,
        entity_id: EntityId,
    ) -> NexusResult<ActionResult> {
        let Some(world) = self.state.as_ref() else {
            return Ok(ActionResult::Rejected {
                reason: "world does not exist",
            });
        };
        let Some(entity) = world.entities.get(&entity_id) else {
            return Ok(ActionResult::Rejected {
                reason: "entity does not exist",
            });
        };
        if entity.kind != EntityKind::Sapling {
            return Ok(ActionResult::Rejected {
                reason: "entity is not a sapling",
            });
        }

        let world_id = world.world_id();
        let payload = DomainEvent::SaplingCut {
            world_id,
            entity_id,
        };
        let accepted = self.commit(action_id, world_id, payload)?;
        Ok(ActionResult::Accepted(accepted))
    }

    fn resolve_advance_time(
        &mut self,
        action_id: ActionId,
        target: WorldTime,
    ) -> NexusResult<ActionResult> {
        let Some(world) = self.state.as_ref() else {
            return Ok(ActionResult::Rejected {
                reason: "world does not exist",
            });
        };
        if target <= world.clock.time {
            return Ok(ActionResult::Rejected {
                reason: "target time must be in the future",
            });
        }

        let world_id = world.world_id();
        let mut event_ids = Vec::new();
        let advanced = self.commit_at(
            action_id,
            world_id,
            DomainEvent::WorldTimeAdvanced {
                world_id,
                to: target,
            },
            target,
        )?;
        event_ids.extend(advanced.event_ids);

        let due: Vec<_> = self
            .state
            .as_ref()
            .expect("world after advance")
            .schedules
            .values()
            .filter(|schedule| schedule.due_at <= target)
            .cloned()
            .collect();

        for schedule in due {
            let evaluation_action = self.next_action_id();
            let payload = self.evaluate_schedule(world_id, &schedule);
            let accepted = self.commit_at(evaluation_action, world_id, payload, target)?;
            event_ids.extend(accepted.event_ids.iter().copied());
            self.action_results
                .insert(evaluation_action, ActionResult::Accepted(accepted));
        }

        Ok(ActionResult::Accepted(AcceptedAction { event_ids }))
    }

    fn evaluate_schedule(
        &self,
        world_id: WorldId,
        schedule: &nexus_domain::ScheduleRecord,
    ) -> DomainEvent {
        match schedule.kind {
            ScheduleKind::MatureSapling { sapling_id } => {
                let Some(world) = self.state.as_ref() else {
                    return DomainEvent::ScheduleVoided {
                        world_id,
                        schedule_id: schedule.id,
                        reason: "world missing",
                    };
                };
                match world.entities.get(&sapling_id) {
                    Some(entity) if entity.kind == EntityKind::Sapling => {
                        DomainEvent::SaplingMatured {
                            world_id,
                            entity_id: sapling_id,
                            schedule_id: schedule.id,
                        }
                    }
                    _ => DomainEvent::ScheduleVoided {
                        world_id,
                        schedule_id: schedule.id,
                        reason: "sapling no longer present",
                    },
                }
            }
        }
    }

    fn commit(
        &mut self,
        action_id: ActionId,
        world_id: WorldId,
        payload: DomainEvent,
    ) -> NexusResult<AcceptedAction> {
        let world_time = self.next_event_time();
        self.commit_at(action_id, world_id, payload, world_time)
    }

    fn commit_at(
        &mut self,
        action_id: ActionId,
        world_id: WorldId,
        payload: DomainEvent,
        world_time: WorldTime,
    ) -> NexusResult<AcceptedAction> {
        let event_id = EventId::new(self.allocate_event_id());
        let record = EventRecord::new(
            event_id,
            action_id,
            world_id,
            self.store.stream_id(),
            self.store.next_revision(),
            world_time,
            payload,
        );

        let mut next_state = self.state.clone();
        apply_event(&mut next_state, &record)?;
        self.store.append(record)?;
        self.state = next_state;

        info!(%event_id, %action_id, %world_time, "event committed");
        Ok(AcceptedAction {
            event_ids: vec![event_id],
        })
    }

    fn next_event_time(&self) -> WorldTime {
        self.state
            .as_ref()
            .map_or(WorldTime::new(1), |state| state.clock.time.advance())
    }

    fn allocate_event_id(&mut self) -> u64 {
        let value = self.next_event_id;
        self.next_event_id += 1;
        value
    }

    fn allocate_world_id(&mut self) -> u64 {
        let value = self.next_world_id;
        self.next_world_id += 1;
        value
    }

    fn allocate_boundary_id(&mut self) -> u64 {
        let value = self.next_boundary_id;
        self.next_boundary_id += 1;
        value
    }

    fn allocate_entity_id(&mut self) -> u64 {
        let value = self.next_entity_id;
        self.next_entity_id += 1;
        value
    }

    fn allocate_schedule_id(&mut self) -> u64 {
        let value = self.next_schedule_id;
        self.next_schedule_id += 1;
        value
    }
}

impl Default for Runtime {
    fn default() -> Self {
        Self::new()
    }
}

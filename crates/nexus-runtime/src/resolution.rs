//! EARST Resolution for Milestones 1–12.

use std::collections::HashMap;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use nexus_core::{
    AccountId, ActionId, BoundaryId, EntityId, EventId, NexusError, NexusResult, ObserverId,
    PersonaId, PlayerId, Revision, ScheduleId, SnapshotId, StreamId, WorldId, WorldTime,
};
use nexus_domain::{
    Action, CREATURE_FOREST_WOLF, CatchUpPolicy, DEBT_DUE_DELAY, EntityKind, FOREST_REGROWTH_DELAY,
    FOREST_TREE_TARGET, HARVEST_DELAY, Lens, RECIPE_SHELTER_V1, REQUESTED_KIND_WOOD,
    ReputationPolicy, ReputationProjection, ReputationStance, SAPLING_MATURATION_DELAY,
    SHELTER_BUILD_DELAY, ScheduleKind, ScheduleRecord, ScheduleStatus, SnapshotRecord,
    TRAVELER_MAX_HEALTH, WOLF_ATTACK_COOLDOWN, WOLF_ATTACK_DAMAGE, WOLF_MAX_ALIVE, WOLF_MAX_HEALTH,
    WOLF_RESPAWN_DELAY, WorldState, apply_event, rebuild_from_snapshot, rebuild_world,
    shelter_quality_from_practice,
};
use nexus_events::{
    AppendBatch, ClientActionBinding, DomainEvent, EventJournal, EventRecord, EventStore,
    PersistedActionOutcome,
};
use nexus_persistence::{SqliteEventJournal, StoredActionOutcome, StoredObserver};
use tracing::{info, instrument};

use crate::result::{AcceptedAction, ActionResult};

/// In-process authoritative runtime for one World stream.
pub struct Runtime {
    store: EventStore,
    state: Option<WorldState>,
    journal: Option<SqliteEventJournal>,
    next_event_id: u64,
    next_world_id: u64,
    next_boundary_id: u64,
    next_entity_id: u64,
    next_schedule_id: u64,
    next_action_id: u64,
    next_snapshot_id: u64,
    next_player_id: u64,
    next_persona_id: u64,
    action_results: HashMap<ActionId, ActionResult>,
    /// Client Action binding to persist with the next commit/rejection.
    pending_client_action: Option<PendingClientAction>,
}

/// Staged Client Action idempotency data (filled before `submit`).
#[derive(Clone, Debug)]
pub struct PendingClientAction {
    /// Player subject.
    pub player_id: PlayerId,
    /// Client-chosen Action id.
    pub client_action_id: u64,
    /// Observer that submitted.
    pub observer_id: ObserverId,
    /// Hash of the Client Action payload.
    pub payload_hash: [u8; 32],
}

impl Runtime {
    /// Creates an empty runtime with no World (memory-only journal).
    #[must_use]
    pub fn new() -> Self {
        Self {
            store: EventStore::new(StreamId::new(1)),
            state: None,
            journal: None,
            next_event_id: 1,
            next_world_id: 1,
            next_boundary_id: 1,
            next_entity_id: 1,
            next_schedule_id: 1,
            next_action_id: 1,
            next_snapshot_id: 1,
            next_player_id: 1,
            next_persona_id: 1,
            action_results: HashMap::new(),
            pending_client_action: None,
        }
    }

    /// Opens a durable Runtime from SQLite without downtime catch-up.
    pub fn open_sqlite(path: impl AsRef<Path>) -> NexusResult<Self> {
        Self::open_sqlite_with_catch_up(path, CatchUpPolicy::None)
    }

    /// Opens a durable Runtime and applies the given downtime catch-up policy.
    pub fn open_sqlite_with_catch_up(
        path: impl AsRef<Path>,
        catch_up: CatchUpPolicy,
    ) -> NexusResult<Self> {
        let journal = SqliteEventJournal::open(path)?;
        Self::from_journal(journal, catch_up)
    }

    /// Opens a durable Runtime, bootstrapping a playable World when the journal is empty.
    pub fn open_or_bootstrap_sqlite(
        path: impl AsRef<Path>,
        world_name: &str,
        entity_name: &str,
    ) -> NexusResult<Self> {
        Self::open_or_bootstrap_sqlite_with_catch_up(
            path,
            world_name,
            entity_name,
            CatchUpPolicy::None,
        )
    }

    /// Opens or bootstraps a durable Runtime with an explicit catch-up policy.
    pub fn open_or_bootstrap_sqlite_with_catch_up(
        path: impl AsRef<Path>,
        world_name: &str,
        entity_name: &str,
        catch_up: CatchUpPolicy,
    ) -> NexusResult<Self> {
        let mut runtime = Self::open_sqlite_with_catch_up(path, catch_up)?;
        if runtime.state.is_none() {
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
            runtime.create_snapshot()?;
        }
        Ok(runtime)
    }

    /// Ensures the playable forest contains a harvestable Tree (Living World host).
    pub fn ensure_harvestable_tree(&mut self) -> NexusResult<()> {
        self.ensure_harvestable_trees(1)
    }

    /// Ensures the forest has at least `minimum` Tree or Sapling Entities.
    ///
    /// Saplings are matured immediately so Clients can harvest without waiting on boot.
    /// Natural regrowth after harvest uses [`FOREST_REGROWTH_DELAY`] instead.
    pub fn ensure_harvestable_trees(&mut self, minimum: usize) -> NexusResult<()> {
        let minimum = minimum.max(1);
        loop {
            let Some(state) = self.state.as_ref() else {
                return Ok(());
            };
            let standing = state
                .entities
                .values()
                .filter(|entity| matches!(entity.kind, EntityKind::Tree | EntityKind::Sapling))
                .count();
            if standing >= minimum {
                break;
            }
            let action_id = self.next_action_id();
            let name = format!("oak-{}", standing + 1);
            match self.submit(Action::PlantSapling { action_id, name })? {
                ActionResult::Accepted(_) | ActionResult::Duplicate(_) => {}
                ActionResult::Rejected { reason } => {
                    return Err(NexusError::Persistence(format!(
                        "ensure harvestable trees plant rejected: {reason}"
                    )));
                }
            }
        }
        let has_sapling = self.state.as_ref().is_some_and(|state| {
            state
                .entities
                .values()
                .any(|entity| entity.kind == EntityKind::Sapling)
        });
        if !has_sapling {
            return Ok(());
        }
        let now = self
            .state
            .as_ref()
            .map_or(0, |state| state.clock.time.get());
        let action_id = self.next_action_id();
        match self.submit(Action::AdvanceTime {
            action_id,
            target: WorldTime::new(now + SAPLING_MATURATION_DELAY),
        })? {
            ActionResult::Accepted(_) | ActionResult::Duplicate(_) => Ok(()),
            ActionResult::Rejected { reason } => Err(NexusError::Persistence(format!(
                "ensure harvestable trees rejected: {reason}"
            ))),
        }
    }

    /// Forest Tree count target used by the Living World host boot.
    #[must_use]
    pub const fn forest_tree_target() -> usize {
        FOREST_TREE_TARGET
    }

    /// Ensures one forest wolf Creature exists (or a respawn is already pending).
    pub fn ensure_forest_creature(&mut self) -> NexusResult<()> {
        let Some(state) = self.state.as_ref() else {
            return Ok(());
        };
        let alive = state
            .entities
            .values()
            .filter(|entity| entity.kind == EntityKind::Creature)
            .count();
        if alive >= WOLF_MAX_ALIVE {
            return Ok(());
        }
        let pending_respawn = state.schedules.values().any(|schedule| {
            matches!(
                &schedule.kind,
                ScheduleKind::CreatureRespawn { definition_id, .. }
                    if definition_id == CREATURE_FOREST_WOLF
            )
        });
        if pending_respawn {
            return Ok(());
        }
        let Some(forest) = state.boundary_by_name("forest") else {
            return Err(NexusError::Persistence(
                "ensure forest creature: forest boundary missing".into(),
            ));
        };
        let boundary_id = forest.id;
        let action_id = self.next_action_id();
        match self.submit(Action::SpawnCreature {
            action_id,
            definition_id: CREATURE_FOREST_WOLF.into(),
            boundary_id,
        })? {
            ActionResult::Accepted(_) | ActionResult::Duplicate(_) => Ok(()),
            ActionResult::Rejected { reason } => Err(NexusError::Persistence(format!(
                "ensure forest creature rejected: {reason}"
            ))),
        }
    }

    /// Ensures a second village Traveler (`trader`) exists for teach/market playtests.
    pub fn ensure_village_trader(&mut self) -> NexusResult<()> {
        self.ensure_named_traveler("trader")
    }

    /// Ensures a Horizon IV gatherer Traveler exists in the village.
    pub fn ensure_gatherer(&mut self) -> NexusResult<()> {
        self.ensure_named_traveler("gatherer")
    }

    /// Ensures a Horizon IV builder Traveler exists in the village.
    pub fn ensure_builder(&mut self) -> NexusResult<()> {
        self.ensure_named_traveler("builder")
    }

    /// Ensures a named Traveler Entity exists (created in the village).
    pub fn ensure_named_traveler(&mut self, name: &str) -> NexusResult<()> {
        let Some(state) = self.state.as_ref() else {
            return Ok(());
        };
        if state
            .entities
            .values()
            .any(|entity| entity.name.eq_ignore_ascii_case(name))
        {
            return Ok(());
        }
        let action_id = self.next_action_id();
        match self.submit(Action::CreateEntity {
            action_id,
            name: name.into(),
        })? {
            ActionResult::Accepted(_) | ActionResult::Duplicate(_) => Ok(()),
            ActionResult::Rejected { reason } => Err(NexusError::Persistence(format!(
                "ensure traveler '{name}' rejected: {reason}"
            ))),
        }
    }

    #[allow(clippy::too_many_lines)]
    fn from_journal(journal: SqliteEventJournal, catch_up: CatchUpPolicy) -> NexusResult<Self> {
        let stream_id = StreamId::new(1);
        let events = journal.read_stream(stream_id)?;
        let (state, next_snapshot_id) = if events.is_empty() {
            (None, 1)
        } else {
            let world_id = events[0].world_id;
            let next_snapshot_id = journal
                .list_snapshots(world_id)?
                .into_iter()
                .map(|snapshot| snapshot.id.get())
                .max()
                .map_or(1, |max| max + 1);
            let state = if let Some(snapshot) = journal.latest_valid_snapshot(world_id)? {
                info!(
                    snapshot_id = snapshot.id.get(),
                    included_commit_position = snapshot.included_commit_position,
                    "reconstructing from snapshot"
                );
                let after =
                    journal.read_stream_after(stream_id, snapshot.included_commit_position)?;
                Some(rebuild_from_snapshot(snapshot.state, &after)?)
            } else {
                info!("reconstructing from full event history");
                Some(rebuild_world(&events)?)
            };
            (state, next_snapshot_id)
        };

        let mut next_event_id = 1;
        let mut next_world_id = 1;
        let mut next_boundary_id = 1;
        let mut next_entity_id = 1;
        let mut next_schedule_id = 1;
        let mut next_action_id = 1;
        let mut next_player_id = 1;
        let mut next_persona_id = 1;
        let mut action_results = HashMap::new();

        for event in &events {
            next_event_id = next_event_id.max(event.id.get() + 1);
            next_action_id = next_action_id.max(event.action_id.get() + 1);
            match &event.payload {
                DomainEvent::WorldCreated {
                    world_id,
                    village_id,
                    forest_id,
                    ..
                } => {
                    next_world_id = next_world_id.max(world_id.get() + 1);
                    next_boundary_id = next_boundary_id
                        .max(village_id.get() + 1)
                        .max(forest_id.get() + 1);
                }
                DomainEvent::EntityCreated { entity_id, .. }
                | DomainEvent::SaplingPlanted { entity_id, .. }
                | DomainEvent::CreatureSpawned { entity_id, .. } => {
                    next_entity_id = next_entity_id.max(entity_id.get() + 1);
                    if let DomainEvent::SaplingPlanted { schedule_id, .. } = &event.payload {
                        next_schedule_id = next_schedule_id.max(schedule_id.get() + 1);
                    }
                }
                DomainEvent::ForestRegrowthScheduled {
                    schedule_id,
                    sapling_id,
                    maturation_schedule_id,
                    ..
                } => {
                    // Reserved maturation / sapling identities are allocated before they
                    // appear in State; reopen must not reuse them.
                    next_schedule_id = next_schedule_id
                        .max(schedule_id.get() + 1)
                        .max(maturation_schedule_id.get() + 1);
                    next_entity_id = next_entity_id.max(sapling_id.get() + 1);
                }
                DomainEvent::LootGenerated { batch_id, .. } => {
                    next_entity_id = next_entity_id.max(batch_id.get() + 1);
                }
                DomainEvent::CreatureRespawnScheduled {
                    schedule_id,
                    entity_id,
                    ..
                } => {
                    next_schedule_id = next_schedule_id.max(schedule_id.get() + 1);
                    next_entity_id = next_entity_id.max(entity_id.get() + 1);
                }
                DomainEvent::HarvestProcessStarted {
                    process_id,
                    wood_batch_id,
                    schedule_id,
                    ..
                } => {
                    next_entity_id = next_entity_id
                        .max(process_id.get() + 1)
                        .max(wood_batch_id.get() + 1);
                    next_schedule_id = next_schedule_id.max(schedule_id.get() + 1);
                }
                DomainEvent::TreeHarvested { wood_batch_id, .. } => {
                    next_entity_id = next_entity_id.max(wood_batch_id.get() + 1);
                }
                DomainEvent::CraftingProcessStarted {
                    process_id,
                    shelter_id,
                    schedule_id,
                    ..
                } => {
                    next_entity_id = next_entity_id
                        .max(process_id.get() + 1)
                        .max(shelter_id.get() + 1);
                    next_schedule_id = next_schedule_id.max(schedule_id.get() + 1);
                }
                DomainEvent::CraftingProcessCompleted { shelter_id, .. } => {
                    next_entity_id = next_entity_id.max(shelter_id.get() + 1);
                }
                DomainEvent::OfferCreated { offer_id, .. } => {
                    next_entity_id = next_entity_id.max(offer_id.get() + 1);
                }
                DomainEvent::DebtCreated {
                    debt_id,
                    schedule_id,
                    ..
                } => {
                    next_entity_id = next_entity_id.max(debt_id.get() + 1);
                    next_schedule_id = next_schedule_id.max(schedule_id.get() + 1);
                }
                DomainEvent::PlayerCreated { player_id, .. } => {
                    next_player_id = next_player_id.max(player_id.get() + 1);
                }
                DomainEvent::PersonaCreated { persona_id, .. } => {
                    next_persona_id = next_persona_id.max(persona_id.get() + 1);
                }
                _ => {}
            }
            if let Ok(Some(outcome)) = journal.resolve_action_outcome(event.action_id) {
                action_results.insert(event.action_id, action_result_from_persisted(&outcome));
            }
        }

        if let Some(world) = &state {
            for schedule_id in world.schedules.keys() {
                next_schedule_id = next_schedule_id.max(schedule_id.get() + 1);
            }
            for entity_id in world.entities.keys() {
                next_entity_id = next_entity_id.max(entity_id.get() + 1);
            }
        }

        let mut runtime = Self {
            store: EventStore::from_events(stream_id, events),
            state,
            journal: Some(journal),
            next_event_id,
            next_world_id,
            next_boundary_id,
            next_entity_id,
            next_schedule_id,
            next_action_id,
            next_snapshot_id,
            next_player_id,
            next_persona_id,
            action_results,
            pending_client_action: None,
        };
        runtime.recover_after_downtime(catch_up)?;
        Ok(runtime)
    }

    /// Recovers overdue schedules after process downtime according to policy.
    pub fn recover_after_downtime(&mut self, catch_up: CatchUpPolicy) -> NexusResult<()> {
        let CatchUpPolicy::WallClock { tick_ms, max_ticks } = catch_up else {
            return Ok(());
        };
        let Some(world_id) = self.world_id() else {
            return Ok(());
        };
        let Some(journal) = &self.journal else {
            return Ok(());
        };
        let Some((_anchored_time, wall_ms)) = journal.world_time_anchor(world_id)? else {
            return Ok(());
        };
        let current = self
            .state
            .as_ref()
            .map(|state| state.clock.time)
            .unwrap_or_default();
        let elapsed = now_ms().saturating_sub(wall_ms);
        let ticks = (elapsed / tick_ms).min(max_ticks);
        if ticks == 0 {
            info!("no wall-clock catch-up ticks required");
            return Ok(());
        }
        let target = WorldTime::new(current.get().saturating_add(ticks));
        info!(
            ticks,
            target = target.get(),
            "catching up world time after downtime"
        );
        let action_id = self.next_action_id();
        match self.submit(Action::AdvanceTime { action_id, target })? {
            ActionResult::Accepted(_) | ActionResult::Duplicate(_) => Ok(()),
            ActionResult::Rejected { reason } => Err(NexusError::Persistence(format!(
                "catch-up advance rejected: {reason}"
            ))),
        }
    }

    /// Creates a durable Observer with the given Lens.
    pub fn create_observer(&mut self, client_name: &str, lens: &Lens) -> NexusResult<ObserverId> {
        let Some(journal) = self.journal.as_mut() else {
            return Err(NexusError::Persistence(
                "observer requires durable journal".into(),
            ));
        };
        let observer_id = journal.next_observer_id()?;
        journal.create_observer(observer_id, client_name, lens)?;
        Ok(observer_id)
    }

    /// Loads a durable Observer.
    pub fn get_observer(&self, observer_id: ObserverId) -> NexusResult<Option<StoredObserver>> {
        let Some(journal) = &self.journal else {
            return Ok(None);
        };
        journal.get_observer(observer_id)
    }

    /// Remembers a Client Action outcome for lost-response recovery.
    pub fn remember_observer_action(
        &mut self,
        observer_id: ObserverId,
        client_action_id: u64,
        outcome: &StoredActionOutcome,
    ) -> NexusResult<()> {
        let Some(journal) = self.journal.as_mut() else {
            return Err(NexusError::Persistence(
                "observer action requires durable journal".into(),
            ));
        };
        journal.remember_observer_action(observer_id, client_action_id, outcome)
    }

    /// Resolves a remembered Observer Action outcome.
    pub fn observer_action_outcome(
        &self,
        observer_id: ObserverId,
        client_action_id: u64,
    ) -> NexusResult<Option<StoredActionOutcome>> {
        let Some(journal) = &self.journal else {
            return Ok(None);
        };
        journal.client_action_outcome_by_observer(observer_id, client_action_id)
    }

    fn persist_pending_client_outcome(
        &mut self,
        pending: &PendingClientAction,
        result: &ActionResult,
        action_id: ActionId,
    ) -> NexusResult<()> {
        let Some(journal) = self.journal.as_mut() else {
            return Ok(());
        };
        let outcome = match result {
            ActionResult::Accepted(_) | ActionResult::Duplicate(_) => StoredActionOutcome::Accepted,
            ActionResult::Rejected { reason } => StoredActionOutcome::Rejected {
                reason: reason.clone(),
            },
        };
        let outcome_json = serde_json::to_string(&outcome).map_err(|error| {
            NexusError::Persistence(format!("serialize client outcome: {error}"))
        })?;
        journal.persist_client_action_outcome(&ClientActionBinding {
            player_id: pending.player_id.get(),
            client_action_id: pending.client_action_id,
            observer_id: pending.observer_id.get(),
            payload_hash: pending.payload_hash,
            internal_action_id: action_id.get(),
            outcome_json,
        })
    }

    /// Creates a durable session credential hash (ADR-0003).
    pub fn create_session_credential(
        &mut self,
        role: &str,
        subject_id: u64,
        observer_id: Option<u64>,
        token_hash: &[u8],
    ) -> NexusResult<u64> {
        let Some(journal) = self.journal.as_mut() else {
            return Err(NexusError::Persistence(
                "session credential requires durable journal".into(),
            ));
        };
        journal.create_credential(role, subject_id, observer_id, token_hash)
    }

    /// Verifies a durable session credential hash (ADR-0003).
    pub fn verify_session_credential(
        &self,
        role: &str,
        subject_id: u64,
        observer_id: Option<u64>,
        token_hash: &[u8],
    ) -> NexusResult<bool> {
        let Some(journal) = &self.journal else {
            return Ok(false);
        };
        journal.verify_credential(role, subject_id, observer_id, token_hash)
    }

    /// Persists a World-scoped Snapshot at the current Event position.
    ///
    /// Snapshots accelerate reconstruction and are never treated as Events.
    pub fn create_snapshot(&mut self) -> NexusResult<SnapshotId> {
        if self.journal.is_none() {
            return Err(NexusError::Persistence(
                "snapshot requires durable journal".into(),
            ));
        }
        let Some(state) = self.state.clone() else {
            return Err(NexusError::NotFound("world"));
        };
        let Some(last) = self.store.events().last().cloned() else {
            return Err(NexusError::NotFound("events"));
        };
        let snapshot_id = SnapshotId::new(self.allocate_snapshot_id());
        let snapshot = SnapshotRecord::capture_world(
            snapshot_id,
            self.store.stream_id(),
            last.stream_revision,
            last.commit_position,
            now_ms(),
            state,
        )?;
        self.journal
            .as_mut()
            .expect("journal checked")
            .save_snapshot(&snapshot)?;
        info!(
            snapshot_id = snapshot_id.get(),
            included_commit_position = last.commit_position,
            "snapshot created"
        );
        Ok(snapshot_id)
    }

    /// Returns how many Snapshots exist for the current World (durable journal only).
    pub fn snapshot_count(&self) -> NexusResult<usize> {
        let Some(journal) = &self.journal else {
            return Err(NexusError::Persistence(
                "snapshot_count requires durable journal".into(),
            ));
        };
        let Some(state) = &self.state else {
            return Err(NexusError::NotFound("world"));
        };
        Ok(journal.list_snapshots(state.world_id())?.len())
    }

    /// Creates a Snapshot when enough commits have accrued since the last one.
    ///
    /// `every_n_commits == 0` disables periodic snapshots. Bootstrap still creates
    /// an initial Snapshot separately.
    pub fn maybe_create_periodic_snapshot(
        &mut self,
        every_n_commits: u64,
    ) -> NexusResult<Option<SnapshotId>> {
        if every_n_commits == 0 || self.journal.is_none() {
            return Ok(None);
        }
        let Some(last) = self.store.events().last() else {
            return Ok(None);
        };
        let current = last.commit_position;
        let world_id = last.world_id;
        let prior = self
            .journal
            .as_ref()
            .expect("journal checked")
            .latest_valid_snapshot(world_id)?
            .map_or(0, |snapshot| snapshot.included_commit_position);
        if current.saturating_sub(prior) < every_n_commits {
            return Ok(None);
        }
        Ok(Some(self.create_snapshot()?))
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

    /// Stages a Client Action binding to persist with the next commit or rejection.
    pub fn begin_client_action(&mut self, pending: PendingClientAction) {
        self.pending_client_action = Some(pending);
    }

    /// Looks up a prior Client Action outcome for the Player key.
    pub fn client_action_outcome(
        &self,
        player_id: PlayerId,
        client_action_id: u64,
    ) -> NexusResult<Option<(Vec<u8>, StoredActionOutcome)>> {
        let Some(journal) = &self.journal else {
            return Ok(None);
        };
        journal.client_action_outcome(player_id.get(), client_action_id)
    }

    /// Submits an Action through Resolution.
    #[instrument(skip(self, action), fields(action_id = %action.action_id()))]
    pub fn submit(&mut self, action: Action) -> NexusResult<ActionResult> {
        let action_id = action.action_id();
        if let Some(existing) = self.lookup_action_result(action_id)? {
            info!(%action_id, "duplicate action short-circuited");
            self.pending_client_action = None;
            return Ok(match existing {
                ActionResult::Accepted(accepted) | ActionResult::Duplicate(accepted) => {
                    ActionResult::Duplicate(accepted)
                }
                ActionResult::Rejected { reason } => ActionResult::Rejected { reason },
            });
        }

        if action_id.get() >= self.next_action_id {
            self.next_action_id = action_id.get() + 1;
        }

        let result = self.resolve(action)?;
        if matches!(result, ActionResult::Rejected { .. }) {
            if let Some(pending) = self.pending_client_action.take() {
                self.persist_pending_client_outcome(&pending, &result, action_id)?;
            }
        } else if self.pending_client_action.is_some() {
            // Accepted path should have consumed pending inside persist_and_apply.
            // If not (e.g. memory-only runtime), drop it.
            self.pending_client_action = None;
        }
        self.action_results.insert(action_id, result.clone());
        Ok(result)
    }

    fn lookup_action_result(&mut self, action_id: ActionId) -> NexusResult<Option<ActionResult>> {
        if let Some(existing) = self.action_results.get(&action_id) {
            return Ok(Some(existing.clone()));
        }
        if let Some(journal) = &self.journal {
            if let Some(outcome) = journal.resolve_action_outcome(action_id)? {
                let result = action_result_from_persisted(&outcome);
                self.action_results.insert(action_id, result.clone());
                return Ok(Some(result));
            }
        }
        Ok(None)
    }

    #[allow(clippy::too_many_lines)]
    fn resolve(&mut self, action: Action) -> NexusResult<ActionResult> {
        match action {
            Action::CreateWorld { action_id, name } => self.resolve_create_world(action_id, name),
            Action::CreateEntity { action_id, name } => self.resolve_create_entity(action_id, name),
            Action::MoveEntity {
                action_id,
                entity_id,
                to_boundary_id,
                expected_revision,
                initiated_by,
            } => self.resolve_move_entity(
                action_id,
                entity_id,
                to_boundary_id,
                expected_revision,
                initiated_by,
            ),
            Action::PlantSapling { action_id, name } => self.resolve_plant_sapling(action_id, name),
            Action::CutSapling {
                action_id,
                entity_id,
            } => self.resolve_cut_sapling(action_id, entity_id),
            Action::AdvanceTime { action_id, target } => {
                self.resolve_advance_time(action_id, target)
            }
            Action::CancelSchedule {
                action_id,
                schedule_id,
            } => self.resolve_cancel_schedule(action_id, schedule_id),
            Action::CreatePlayer {
                action_id,
                account_id,
                display_name,
            } => self.resolve_create_player(action_id, account_id, display_name),
            Action::CreatePersona {
                action_id,
                player_id,
                name,
            } => self.resolve_create_persona(action_id, player_id, name),
            Action::GrantEntityControl {
                action_id,
                player_id,
                entity_id,
            } => self.resolve_grant_entity_control(action_id, player_id, entity_id),
            Action::RevokeEntityControl {
                action_id,
                player_id,
                entity_id,
            } => self.resolve_revoke_entity_control(action_id, player_id, entity_id),
            Action::TransferEntityControl {
                action_id,
                from_player_id,
                to_player_id,
                entity_id,
            } => self.resolve_transfer_entity_control(
                action_id,
                from_player_id,
                to_player_id,
                entity_id,
            ),
            Action::HarvestTree {
                action_id,
                tree_id,
                harvester_id,
                initiated_by,
            } => self.resolve_harvest_tree(action_id, tree_id, harvester_id, initiated_by),
            Action::LearnShelterRecipe {
                action_id,
                entity_id,
                initiated_by,
            } => self.resolve_learn_shelter_recipe(action_id, entity_id, initiated_by),
            Action::StartBuildShelter {
                action_id,
                builder_id,
                wood_batch_id,
                initiated_by,
            } => {
                self.resolve_start_build_shelter(action_id, builder_id, wood_batch_id, initiated_by)
            }
            Action::CancelCraftingProcess {
                action_id,
                process_id,
                initiated_by,
            } => self.resolve_cancel_crafting_process(action_id, process_id, initiated_by),
            Action::CancelHarvestProcess {
                action_id,
                process_id,
                initiated_by,
            } => self.resolve_cancel_harvest_process(action_id, process_id, initiated_by),
            Action::TeachShelterRecipe {
                action_id,
                teacher_id,
                learner_id,
                initiated_by,
            } => self.resolve_teach_shelter_recipe(action_id, teacher_id, learner_id, initiated_by),
            Action::ObserveShelterBuild {
                action_id,
                observer_id,
                process_id,
                initiated_by,
            } => {
                self.resolve_observe_shelter_build(action_id, observer_id, process_id, initiated_by)
            }
            Action::RegisterBuildersGuildPolicy { action_id } => {
                self.resolve_register_builders_guild(action_id)
            }
            Action::PublishReputationPolicyVersion {
                action_id,
                policy_id,
                complete_weight,
                cancel_weight,
                debt_default_weight,
            } => self.resolve_publish_reputation_policy(
                action_id,
                policy_id,
                complete_weight,
                cancel_weight,
                debt_default_weight,
            ),
            Action::RecordPrivateReputationNote {
                action_id,
                author_id,
                subject_id,
                label,
                initiated_by,
            } => self.resolve_private_note(action_id, author_id, subject_id, label, initiated_by),
            Action::CreateBarterOffer {
                action_id,
                offerer_id,
                offered_batch_id,
                initiated_by,
            } => self.resolve_create_barter_offer(
                action_id,
                offerer_id,
                offered_batch_id,
                initiated_by,
            ),
            Action::AcceptOffer {
                action_id,
                offer_id,
                acceptor_id,
                payment_batch_id,
                deferred,
                initiated_by,
            } => self.resolve_accept_offer(
                action_id,
                offer_id,
                acceptor_id,
                payment_batch_id,
                deferred,
                initiated_by,
            ),
            Action::CancelOffer {
                action_id,
                offer_id,
                initiated_by,
            } => self.resolve_cancel_offer(action_id, offer_id, initiated_by),
            Action::RepayDebt {
                action_id,
                debt_id,
                payer_id,
                initiated_by,
            } => self.resolve_repay_debt(action_id, debt_id, payer_id, initiated_by),
            Action::SpawnCreature {
                action_id,
                definition_id,
                boundary_id,
            } => self.resolve_spawn_creature(action_id, definition_id, boundary_id),
            Action::DespawnCreature {
                action_id,
                entity_id,
            } => self.resolve_despawn_creature(action_id, entity_id),
            Action::Attack {
                action_id,
                attacker_id,
                target_id,
                initiated_by,
            } => self.resolve_attack(action_id, attacker_id, target_id, initiated_by),
        }
    }

    fn resolve_create_world(
        &mut self,
        action_id: ActionId,
        name: String,
    ) -> NexusResult<ActionResult> {
        if name.trim().is_empty() {
            return self.reject(action_id, "world name must not be empty");
        }
        if self.state.is_some() {
            return self.reject(action_id, "world already exists");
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
            return self.reject(action_id, "entity name must not be empty");
        }
        let Some(world) = self.state.as_ref() else {
            return self.reject(action_id, "world does not exist");
        };
        let Some(village) = world.boundary_by_name("village") else {
            return self.reject(action_id, "village boundary missing");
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
        initiated_by: Option<PlayerId>,
    ) -> NexusResult<ActionResult> {
        let Some(world) = self.state.as_ref() else {
            return self.reject(action_id, "world does not exist");
        };
        if world.revision != expected_revision {
            return self.reject(action_id, "stale revision");
        }
        if let Some(player_id) = initiated_by {
            if !world.players.contains_key(&player_id) {
                return self.reject(action_id, "player does not exist");
            }
            if !world.player_controls(player_id, entity_id) {
                return self.reject(action_id, "player does not control entity");
            }
        }
        let Some(entity) = world.entities.get(&entity_id) else {
            return self.reject(action_id, "entity does not exist");
        };
        if !matches!(entity.kind, EntityKind::Traveler | EntityKind::Creature) {
            return self.reject(action_id, "entity cannot move");
        }
        if !world.boundaries.contains_key(&to_boundary_id) {
            return self.reject(action_id, "destination boundary does not exist");
        }
        if entity.boundary_id == to_boundary_id {
            return self.reject(action_id, "entity already at destination");
        }
        if !world.are_connected(entity.boundary_id, to_boundary_id) {
            return self.reject(action_id, "boundaries are not connected");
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

    fn resolve_create_player(
        &mut self,
        action_id: ActionId,
        account_id: AccountId,
        display_name: String,
    ) -> NexusResult<ActionResult> {
        if display_name.trim().is_empty() {
            return self.reject(action_id, "player display name must not be empty");
        }
        let Some(world) = self.state.as_ref() else {
            return self.reject(action_id, "world does not exist");
        };
        let world_id = world.world_id();
        let player_id = PlayerId::new(self.allocate_player_id());
        let payload = DomainEvent::PlayerCreated {
            world_id,
            player_id,
            account_id,
            display_name,
        };
        let accepted = self.commit(action_id, world_id, payload)?;
        Ok(ActionResult::Accepted(accepted))
    }

    fn resolve_create_persona(
        &mut self,
        action_id: ActionId,
        player_id: PlayerId,
        name: String,
    ) -> NexusResult<ActionResult> {
        if name.trim().is_empty() {
            return self.reject(action_id, "persona name must not be empty");
        }
        let Some(world) = self.state.as_ref() else {
            return self.reject(action_id, "world does not exist");
        };
        if !world.players.contains_key(&player_id) {
            return self.reject(action_id, "player does not exist");
        }
        let world_id = world.world_id();
        let persona_id = PersonaId::new(self.allocate_persona_id());
        let payload = DomainEvent::PersonaCreated {
            world_id,
            persona_id,
            player_id,
            name,
        };
        let accepted = self.commit(action_id, world_id, payload)?;
        Ok(ActionResult::Accepted(accepted))
    }

    fn resolve_grant_entity_control(
        &mut self,
        action_id: ActionId,
        player_id: PlayerId,
        entity_id: EntityId,
    ) -> NexusResult<ActionResult> {
        let Some(world) = self.state.as_ref() else {
            return self.reject(action_id, "world does not exist");
        };
        if !world.players.contains_key(&player_id) {
            return self.reject(action_id, "player does not exist");
        }
        if !world.contains_entity(entity_id) {
            return self.reject(action_id, "entity does not exist");
        }
        if world.player_controls(player_id, entity_id) {
            return self.reject(action_id, "control already granted");
        }
        let world_id = world.world_id();
        let payload = DomainEvent::EntityControlGranted {
            world_id,
            player_id,
            entity_id,
        };
        let accepted = self.commit(action_id, world_id, payload)?;
        Ok(ActionResult::Accepted(accepted))
    }

    fn resolve_revoke_entity_control(
        &mut self,
        action_id: ActionId,
        player_id: PlayerId,
        entity_id: EntityId,
    ) -> NexusResult<ActionResult> {
        let Some(world) = self.state.as_ref() else {
            return self.reject(action_id, "world does not exist");
        };
        if !world.player_controls(player_id, entity_id) {
            return self.reject(action_id, "control grant does not exist");
        }
        let world_id = world.world_id();
        let payload = DomainEvent::EntityControlRevoked {
            world_id,
            player_id,
            entity_id,
        };
        let accepted = self.commit(action_id, world_id, payload)?;
        Ok(ActionResult::Accepted(accepted))
    }

    fn resolve_transfer_entity_control(
        &mut self,
        action_id: ActionId,
        from_player_id: PlayerId,
        to_player_id: PlayerId,
        entity_id: EntityId,
    ) -> NexusResult<ActionResult> {
        let Some(world) = self.state.as_ref() else {
            return self.reject(action_id, "world does not exist");
        };
        if from_player_id == to_player_id {
            return self.reject(action_id, "transfer requires distinct players");
        }
        if !world.player_controls(from_player_id, entity_id) {
            return self.reject(action_id, "source player does not control entity");
        }
        if !world.players.contains_key(&to_player_id) {
            return self.reject(action_id, "target player does not exist");
        }
        if world.player_controls(to_player_id, entity_id) {
            return self.reject(action_id, "target player already controls entity");
        }
        let world_id = world.world_id();
        let payload = DomainEvent::EntityControlTransferred {
            world_id,
            from_player_id,
            to_player_id,
            entity_id,
        };
        let accepted = self.commit(action_id, world_id, payload)?;
        Ok(ActionResult::Accepted(accepted))
    }

    fn require_control(
        &self,
        initiated_by: Option<PlayerId>,
        entity_id: EntityId,
    ) -> Option<ActionResult> {
        let Some(world) = self.state.as_ref() else {
            return Some(ActionResult::rejected("world does not exist"));
        };
        if let Some(player_id) = initiated_by {
            if !world.players.contains_key(&player_id) {
                return Some(ActionResult::rejected("player does not exist"));
            }
            if !world.player_controls(player_id, entity_id) {
                return Some(ActionResult::rejected("player does not control entity"));
            }
        }
        None
    }

    fn resolve_harvest_tree(
        &mut self,
        action_id: ActionId,
        tree_id: EntityId,
        harvester_id: EntityId,
        initiated_by: Option<PlayerId>,
    ) -> NexusResult<ActionResult> {
        if let Some(rejected) = self.require_control(initiated_by, harvester_id) {
            return Ok(rejected);
        }
        let Some(world) = self.state.as_ref() else {
            return self.reject(action_id, "world does not exist");
        };
        let Some(tree) = world.entities.get(&tree_id) else {
            return self.reject(action_id, "tree does not exist");
        };
        if tree.kind != EntityKind::Tree {
            return self.reject(action_id, "entity is not a tree");
        }
        let Some(harvester) = world.entities.get(&harvester_id) else {
            return self.reject(action_id, "harvester does not exist");
        };
        if harvester.kind != EntityKind::Traveler {
            return self.reject(action_id, "harvester cannot gather");
        }
        if harvester.boundary_id != tree.boundary_id {
            return self.reject(action_id, "tree is not in the same boundary");
        }
        let tree_busy = world
            .schedules
            .values()
            .any(|schedule| match &schedule.kind {
                ScheduleKind::CompleteHarvest {
                    tree_id: scheduled, ..
                } => *scheduled == tree_id,
                _ => false,
            });
        if tree_busy {
            return self.reject(action_id, "tree is already being harvested");
        }
        let world_id = world.world_id();
        let boundary_id = tree.boundary_id;
        let process_id = EntityId::new(self.allocate_entity_id());
        let wood_batch_id = EntityId::new(self.allocate_entity_id());
        let schedule_id = ScheduleId::new(self.allocate_schedule_id());
        let started_at = self.next_event_time();
        let completes_at = WorldTime::new(started_at.get() + HARVEST_DELAY);
        let payload = DomainEvent::HarvestProcessStarted {
            world_id,
            process_id,
            tree_id,
            harvester_id,
            wood_batch_id,
            schedule_id,
            completes_at,
            boundary_id,
        };
        let accepted = self.commit_at(action_id, world_id, payload, started_at)?;
        Ok(ActionResult::Accepted(accepted))
    }

    fn resolve_cancel_harvest_process(
        &mut self,
        action_id: ActionId,
        process_id: EntityId,
        initiated_by: Option<PlayerId>,
    ) -> NexusResult<ActionResult> {
        let (world_id, schedule_id, harvester_id) = {
            let Some(world) = self.state.as_ref() else {
                return self.reject(action_id, "world does not exist");
            };
            let Some(process) = world.entities.get(&process_id) else {
                return self.reject(action_id, "process does not exist");
            };
            if process.kind != EntityKind::HarvestProcess {
                return self.reject(action_id, "entity is not a harvest process");
            }
            let Some(schedule) = world
                .schedules
                .values()
                .find(|schedule| match &schedule.kind {
                    ScheduleKind::CompleteHarvest {
                        process_id: scheduled,
                        ..
                    } => *scheduled == process_id,
                    _ => false,
                })
            else {
                return self.reject(action_id, "process schedule missing");
            };
            let ScheduleKind::CompleteHarvest { harvester_id, .. } = &schedule.kind else {
                return self.reject(action_id, "process schedule missing");
            };
            (world.world_id(), schedule.id, *harvester_id)
        };
        if let Some(rejected) = self.require_control(initiated_by, harvester_id) {
            return Ok(rejected);
        }
        let payload = DomainEvent::HarvestProcessCancelled {
            world_id,
            process_id,
            schedule_id,
            harvester_id,
        };
        let accepted = self.commit(action_id, world_id, payload)?;
        Ok(ActionResult::Accepted(accepted))
    }

    fn resolve_learn_shelter_recipe(
        &mut self,
        action_id: ActionId,
        entity_id: EntityId,
        initiated_by: Option<PlayerId>,
    ) -> NexusResult<ActionResult> {
        if let Some(rejected) = self.require_control(initiated_by, entity_id) {
            return Ok(rejected);
        }
        let Some(world) = self.state.as_ref() else {
            return self.reject(action_id, "world does not exist");
        };
        if !world.contains_entity(entity_id) {
            return self.reject(action_id, "entity does not exist");
        }
        if world.knows_recipe(entity_id, RECIPE_SHELTER_V1) {
            return self.reject(action_id, "recipe already known");
        }
        let world_id = world.world_id();
        let payload = DomainEvent::RecipeKnowledgeAcquired {
            world_id,
            entity_id,
            recipe_id: RECIPE_SHELTER_V1.into(),
            source: "direct".into(),
        };
        let accepted = self.commit(action_id, world_id, payload)?;
        Ok(ActionResult::Accepted(accepted))
    }

    fn resolve_teach_shelter_recipe(
        &mut self,
        action_id: ActionId,
        teacher_id: EntityId,
        learner_id: EntityId,
        initiated_by: Option<PlayerId>,
    ) -> NexusResult<ActionResult> {
        if let Some(rejected) = self.require_control(initiated_by, teacher_id) {
            return Ok(rejected);
        }
        let Some(world) = self.state.as_ref() else {
            return self.reject(action_id, "world does not exist");
        };
        if teacher_id == learner_id {
            return self.reject(action_id, "teacher and learner must differ");
        }
        let Some(teacher) = world.entities.get(&teacher_id) else {
            return self.reject(action_id, "teacher does not exist");
        };
        let Some(learner) = world.entities.get(&learner_id) else {
            return self.reject(action_id, "learner does not exist");
        };
        if teacher.boundary_id != learner.boundary_id {
            return self.reject(action_id, "teacher and learner must share a boundary");
        }
        if !world.knows_recipe(teacher_id, RECIPE_SHELTER_V1) {
            return self.reject(action_id, "teacher lacks recipe knowledge");
        }
        if world.knows_recipe(learner_id, RECIPE_SHELTER_V1) {
            return self.reject(action_id, "recipe already known");
        }
        let world_id = world.world_id();
        let payload = DomainEvent::RecipeKnowledgeAcquired {
            world_id,
            entity_id: learner_id,
            recipe_id: RECIPE_SHELTER_V1.into(),
            source: format!("taught:{}", teacher_id.get()),
        };
        let accepted = self.commit(action_id, world_id, payload)?;
        Ok(ActionResult::Accepted(accepted))
    }

    fn resolve_observe_shelter_build(
        &mut self,
        action_id: ActionId,
        observer_id: EntityId,
        process_id: EntityId,
        initiated_by: Option<PlayerId>,
    ) -> NexusResult<ActionResult> {
        if let Some(rejected) = self.require_control(initiated_by, observer_id) {
            return Ok(rejected);
        }
        let Some(world) = self.state.as_ref() else {
            return self.reject(action_id, "world does not exist");
        };
        let Some(observer) = world.entities.get(&observer_id) else {
            return self.reject(action_id, "observer does not exist");
        };
        let Some(process) = world.entities.get(&process_id) else {
            return self.reject(action_id, "process does not exist");
        };
        if process.kind != EntityKind::CraftingProcess {
            return self.reject(action_id, "entity is not a crafting process");
        }
        if observer.boundary_id != process.boundary_id {
            return self.reject(action_id, "observer must share process boundary");
        }
        if world.knows_recipe(observer_id, RECIPE_SHELTER_V1) {
            return self.reject(action_id, "recipe already known");
        }
        let world_id = world.world_id();
        let payload = DomainEvent::RecipeKnowledgeAcquired {
            world_id,
            entity_id: observer_id,
            recipe_id: RECIPE_SHELTER_V1.into(),
            source: format!("observed:{}", process_id.get()),
        };
        let accepted = self.commit(action_id, world_id, payload)?;
        Ok(ActionResult::Accepted(accepted))
    }

    fn resolve_start_build_shelter(
        &mut self,
        action_id: ActionId,
        builder_id: EntityId,
        wood_batch_id: EntityId,
        initiated_by: Option<PlayerId>,
    ) -> NexusResult<ActionResult> {
        if let Some(rejected) = self.require_control(initiated_by, builder_id) {
            return Ok(rejected);
        }
        let Some(world) = self.state.as_ref() else {
            return self.reject(action_id, "world does not exist");
        };
        let Some(builder) = world.entities.get(&builder_id) else {
            return self.reject(action_id, "builder does not exist");
        };
        if builder.kind != EntityKind::Traveler {
            return self.reject(action_id, "builder cannot craft");
        }
        if !world.knows_recipe(builder_id, RECIPE_SHELTER_V1) {
            return self.reject(action_id, "recipe knowledge required");
        }
        let Some(batch) = world.entities.get(&wood_batch_id) else {
            return self.reject(action_id, "wood batch does not exist");
        };
        if batch.kind != EntityKind::WoodBatch {
            return self.reject(action_id, "entity is not a wood batch");
        }
        if world.holder_of(wood_batch_id) != Some(builder_id) {
            return self.reject(action_id, "builder does not hold wood batch");
        }
        let world_id = world.world_id();
        let boundary_id = builder.boundary_id;
        let process_id = EntityId::new(self.allocate_entity_id());
        let shelter_id = EntityId::new(self.allocate_entity_id());
        let schedule_id = ScheduleId::new(self.allocate_schedule_id());
        let started_at = self.next_event_time();
        let completes_at = WorldTime::new(started_at.get() + SHELTER_BUILD_DELAY);
        let payload = DomainEvent::CraftingProcessStarted {
            world_id,
            process_id,
            recipe_id: RECIPE_SHELTER_V1.into(),
            initiator_id: builder_id,
            consumed_batch_id: wood_batch_id,
            shelter_id,
            schedule_id,
            completes_at,
            boundary_id,
        };
        let accepted = self.commit_at(action_id, world_id, payload, started_at)?;
        Ok(ActionResult::Accepted(accepted))
    }

    fn resolve_cancel_crafting_process(
        &mut self,
        action_id: ActionId,
        process_id: EntityId,
        initiated_by: Option<PlayerId>,
    ) -> NexusResult<ActionResult> {
        let (world_id, schedule_id, initiator_id) = {
            let Some(world) = self.state.as_ref() else {
                return self.reject(action_id, "world does not exist");
            };
            let Some(process) = world.entities.get(&process_id) else {
                return self.reject(action_id, "process does not exist");
            };
            if process.kind != EntityKind::CraftingProcess {
                return self.reject(action_id, "entity is not a crafting process");
            }
            let Some(schedule) = world
                .schedules
                .values()
                .find(|schedule| match &schedule.kind {
                    ScheduleKind::CompleteCraftingProcess {
                        process_id: scheduled,
                        ..
                    } => *scheduled == process_id,
                    ScheduleKind::MatureSapling { .. }
                    | ScheduleKind::DebtDue { .. }
                    | ScheduleKind::CompleteHarvest { .. }
                    | ScheduleKind::RegrowForest { .. }
                    | ScheduleKind::CreatureRespawn { .. } => false,
                })
            else {
                return self.reject(action_id, "process schedule missing");
            };
            let ScheduleKind::CompleteCraftingProcess { initiator_id, .. } = &schedule.kind else {
                return self.reject(action_id, "process schedule missing");
            };
            (world.world_id(), schedule.id, *initiator_id)
        };
        if let Some(rejected) = self.require_control(initiated_by, initiator_id) {
            return Ok(rejected);
        }
        let payload = DomainEvent::CraftingProcessCancelled {
            world_id,
            process_id,
            schedule_id,
            initiator_id,
        };
        let accepted = self.commit(action_id, world_id, payload)?;
        Ok(ActionResult::Accepted(accepted))
    }

    fn resolve_register_builders_guild(
        &mut self,
        action_id: ActionId,
    ) -> NexusResult<ActionResult> {
        let Some(world) = self.state.as_ref() else {
            return self.reject(action_id, "world does not exist");
        };
        if world.reputation_policies.contains_key("builders_guild") {
            return self.reject(action_id, "builders guild policy already registered");
        }
        let world_id = world.world_id();
        let policy = ReputationPolicy::builders_guild_v1();
        let payload = DomainEvent::ReputationPolicyRegistered {
            world_id,
            policy_id: policy.policy_id,
            version: policy.version,
            context: policy.context,
            complete_weight: policy.complete_weight,
            cancel_weight: policy.cancel_weight,
            debt_default_weight: policy.debt_default_weight,
        };
        let accepted = self.commit(action_id, world_id, payload)?;
        Ok(ActionResult::Accepted(accepted))
    }

    fn resolve_publish_reputation_policy(
        &mut self,
        action_id: ActionId,
        policy_id: String,
        complete_weight: i32,
        cancel_weight: i32,
        debt_default_weight: i32,
    ) -> NexusResult<ActionResult> {
        let Some(world) = self.state.as_ref() else {
            return self.reject(action_id, "world does not exist");
        };
        let Some(existing) = world.reputation_policies.get(&policy_id) else {
            return self.reject(action_id, "reputation policy does not exist");
        };
        let world_id = world.world_id();
        let version = existing.version.saturating_add(1);
        let context = existing.context.clone();
        let payload = DomainEvent::ReputationPolicyVersionPublished {
            world_id,
            policy_id,
            version,
            context,
            complete_weight,
            cancel_weight,
            debt_default_weight,
        };
        let accepted = self.commit(action_id, world_id, payload)?;
        Ok(ActionResult::Accepted(accepted))
    }

    fn resolve_private_note(
        &mut self,
        action_id: ActionId,
        author_id: EntityId,
        subject_id: EntityId,
        label: String,
        initiated_by: Option<PlayerId>,
    ) -> NexusResult<ActionResult> {
        if let Some(rejected) = self.require_control(initiated_by, author_id) {
            return Ok(rejected);
        }
        if label.trim().is_empty() {
            return self.reject(action_id, "note label must not be empty");
        }
        let Some(world) = self.state.as_ref() else {
            return self.reject(action_id, "world does not exist");
        };
        if !world.contains_entity(author_id) || !world.contains_entity(subject_id) {
            return self.reject(action_id, "author or subject missing");
        }
        let world_id = world.world_id();
        let note_id = world.private_reputation_notes.len() as u64 + 1;
        let payload = DomainEvent::PrivateReputationNoteRecorded {
            world_id,
            note_id,
            author_id,
            subject_id,
            label,
        };
        let accepted = self.commit(action_id, world_id, payload)?;
        Ok(ActionResult::Accepted(accepted))
    }

    fn resolve_create_barter_offer(
        &mut self,
        action_id: ActionId,
        offerer_id: EntityId,
        offered_batch_id: EntityId,
        initiated_by: Option<PlayerId>,
    ) -> NexusResult<ActionResult> {
        if let Some(rejected) = self.require_control(initiated_by, offerer_id) {
            return Ok(rejected);
        }
        let Some(world) = self.state.as_ref() else {
            return self.reject(action_id, "world does not exist");
        };
        let Some(offerer) = world.entities.get(&offerer_id) else {
            return self.reject(action_id, "offerer does not exist");
        };
        let Some(village) = world.boundary_by_name("village") else {
            return self.reject(action_id, "village boundary missing");
        };
        if offerer.boundary_id != village.id {
            return self.reject(action_id, "offers require village market boundary");
        }
        let Some(batch) = world.entities.get(&offered_batch_id) else {
            return self.reject(action_id, "offered batch does not exist");
        };
        if batch.kind != EntityKind::WoodBatch {
            return self.reject(action_id, "entity is not a wood batch");
        }
        if world.holder_of(offered_batch_id) != Some(offerer_id) {
            return self.reject(action_id, "offerer does not hold offered batch");
        }
        if world
            .market_offers
            .values()
            .any(|offer| offer.offered_batch_id == offered_batch_id)
        {
            return self.reject(action_id, "batch already offered");
        }
        let world_id = world.world_id();
        let boundary_id = village.id;
        let offer_id = EntityId::new(self.allocate_entity_id());
        let payload = DomainEvent::OfferCreated {
            world_id,
            offer_id,
            offerer_id,
            offered_batch_id,
            requested_kind: REQUESTED_KIND_WOOD.into(),
            boundary_id,
        };
        let accepted = self.commit(action_id, world_id, payload)?;
        Ok(ActionResult::Accepted(accepted))
    }

    #[allow(clippy::too_many_lines)]
    fn resolve_accept_offer(
        &mut self,
        action_id: ActionId,
        offer_id: EntityId,
        acceptor_id: EntityId,
        payment_batch_id: EntityId,
        deferred: bool,
        initiated_by: Option<PlayerId>,
    ) -> NexusResult<ActionResult> {
        if let Some(rejected) = self.require_control(initiated_by, acceptor_id) {
            return Ok(rejected);
        }
        let (world_id, offer) = {
            let Some(world) = self.state.as_ref() else {
                return self.reject(action_id, "world does not exist");
            };
            let Some(offer) = world.market_offers.get(&offer_id).cloned() else {
                return self.reject(action_id, "offer does not exist");
            };
            let Some(acceptor) = world.entities.get(&acceptor_id) else {
                return self.reject(action_id, "acceptor does not exist");
            };
            if acceptor.boundary_id != offer.boundary_id {
                return self.reject(action_id, "accept requires market co-location");
            }
            let Some(offerer) = world.entities.get(&offer.offerer_id) else {
                return self.reject(action_id, "offerer does not exist");
            };
            if offerer.boundary_id != offer.boundary_id {
                return self.reject(action_id, "offerer left market boundary");
            }
            if offer.offerer_id == acceptor_id {
                return self.reject(action_id, "cannot accept own offer");
            }
            if world.holder_of(offer.offered_batch_id) != Some(offer.offerer_id) {
                return self.reject(action_id, "offered batch no longer held");
            }
            let Some(payment) = world.entities.get(&payment_batch_id) else {
                return self.reject(action_id, "payment batch does not exist");
            };
            if !offer.accepts_kind(payment.kind) {
                return self.reject(action_id, "payment kind does not match offer");
            }
            if world.holder_of(payment_batch_id) != Some(acceptor_id) {
                return self.reject(action_id, "acceptor does not hold payment batch");
            }
            if payment_batch_id == offer.offered_batch_id {
                return self.reject(action_id, "payment cannot be the offered batch");
            }
            if payment.boundary_id != offer.boundary_id {
                return self.reject(action_id, "payment batch not at market");
            }
            (world.world_id(), offer)
        };
        if deferred {
            // M14: deferred credit requires non-Negative builders_guild stance.
            if let Some(projection) = self.project_reputation("builders_guild", acceptor_id) {
                if projection.stance == ReputationStance::Negative {
                    return self.reject(action_id, "builders_guild stance rejects deferred credit");
                }
            }
        }
        let mut payloads = vec![
            DomainEvent::HoldingTransferred {
                world_id,
                batch_id: offer.offered_batch_id,
                from_holder_id: offer.offerer_id,
                to_holder_id: acceptor_id,
            },
            DomainEvent::OfferAccepted {
                world_id,
                offer_id,
                acceptor_id,
                deferred,
                payment_batch_id,
            },
        ];
        if deferred {
            let debt_id = EntityId::new(self.allocate_entity_id());
            let schedule_id = ScheduleId::new(self.allocate_schedule_id());
            let created_at = self.next_event_time();
            let due_at = WorldTime::new(created_at.get() + DEBT_DUE_DELAY);
            payloads.push(DomainEvent::DebtCreated {
                world_id,
                debt_id,
                debtor_id: acceptor_id,
                creditor_id: offer.offerer_id,
                owed_batch_id: payment_batch_id,
                schedule_id,
                due_at,
                boundary_id: offer.boundary_id,
            });
        } else {
            payloads.push(DomainEvent::HoldingTransferred {
                world_id,
                batch_id: payment_batch_id,
                from_holder_id: acceptor_id,
                to_holder_id: offer.offerer_id,
            });
            payloads.push(DomainEvent::ExchangeCompleted {
                world_id,
                offer_id,
                offered_batch_id: offer.offered_batch_id,
                payment_batch_id,
                offerer_id: offer.offerer_id,
                acceptor_id,
            });
        }
        let accepted = self.commit_many(action_id, world_id, payloads)?;
        Ok(ActionResult::Accepted(accepted))
    }

    fn resolve_cancel_offer(
        &mut self,
        action_id: ActionId,
        offer_id: EntityId,
        initiated_by: Option<PlayerId>,
    ) -> NexusResult<ActionResult> {
        let offerer_id = {
            let Some(world) = self.state.as_ref() else {
                return self.reject(action_id, "world does not exist");
            };
            let Some(offer) = world.market_offers.get(&offer_id) else {
                return self.reject(action_id, "offer does not exist");
            };
            offer.offerer_id
        };
        if let Some(rejected) = self.require_control(initiated_by, offerer_id) {
            return Ok(rejected);
        }
        let world_id = self.state.as_ref().expect("world").world_id();
        let accepted = self.commit(
            action_id,
            world_id,
            DomainEvent::OfferCancelled { world_id, offer_id },
        )?;
        Ok(ActionResult::Accepted(accepted))
    }

    fn resolve_repay_debt(
        &mut self,
        action_id: ActionId,
        debt_id: EntityId,
        payer_id: EntityId,
        initiated_by: Option<PlayerId>,
    ) -> NexusResult<ActionResult> {
        if let Some(rejected) = self.require_control(initiated_by, payer_id) {
            return Ok(rejected);
        }
        let Some(world) = self.state.as_ref() else {
            return self.reject(action_id, "world does not exist");
        };
        let Some(debt) = world.debts.get(&debt_id).cloned() else {
            return self.reject(action_id, "debt does not exist");
        };
        if debt.debtor_id != payer_id {
            return self.reject(action_id, "payer is not the debtor");
        }
        if world.holder_of(debt.owed_batch_id) != Some(payer_id) {
            return self.reject(action_id, "debtor does not hold owed batch");
        }
        let Some(payer) = world.entities.get(&payer_id) else {
            return self.reject(action_id, "payer does not exist");
        };
        let Some(creditor) = world.entities.get(&debt.creditor_id) else {
            return self.reject(action_id, "creditor does not exist");
        };
        if payer.boundary_id != creditor.boundary_id {
            return self.reject(action_id, "repay requires co-location");
        }
        let world_id = world.world_id();
        let payloads = vec![
            DomainEvent::HoldingTransferred {
                world_id,
                batch_id: debt.owed_batch_id,
                from_holder_id: payer_id,
                to_holder_id: debt.creditor_id,
            },
            DomainEvent::DebtRepaid {
                world_id,
                debt_id,
                schedule_id: debt.schedule_id,
                owed_batch_id: debt.owed_batch_id,
                debtor_id: debt.debtor_id,
                creditor_id: debt.creditor_id,
            },
        ];
        let accepted = self.commit_many(action_id, world_id, payloads)?;
        Ok(ActionResult::Accepted(accepted))
    }

    fn resolve_spawn_creature(
        &mut self,
        action_id: ActionId,
        definition_id: String,
        boundary_id: BoundaryId,
    ) -> NexusResult<ActionResult> {
        if definition_id != CREATURE_FOREST_WOLF {
            return self.reject(action_id, "unknown creature definition");
        }
        let Some(world) = self.state.as_ref() else {
            return self.reject(action_id, "world does not exist");
        };
        if !world.boundaries.contains_key(&boundary_id) {
            return self.reject(action_id, "boundary does not exist");
        }
        let alive = world
            .entities
            .values()
            .filter(|entity| entity.kind == EntityKind::Creature)
            .count();
        if alive >= WOLF_MAX_ALIVE {
            return self.reject(action_id, "creature population limit reached");
        }
        let world_id = world.world_id();
        let entity_id = EntityId::new(self.allocate_entity_id());
        let payload = DomainEvent::CreatureSpawned {
            world_id,
            entity_id,
            definition_id,
            name: "wolf".into(),
            boundary_id,
            max_health: WOLF_MAX_HEALTH,
            completes_schedule_id: None,
        };
        let accepted = self.commit(action_id, world_id, payload)?;
        Ok(ActionResult::Accepted(accepted))
    }

    fn resolve_despawn_creature(
        &mut self,
        action_id: ActionId,
        entity_id: EntityId,
    ) -> NexusResult<ActionResult> {
        let Some(world) = self.state.as_ref() else {
            return self.reject(action_id, "world does not exist");
        };
        let Some(entity) = world.entities.get(&entity_id) else {
            return self.reject(action_id, "entity does not exist");
        };
        if entity.kind != EntityKind::Creature {
            return self.reject(action_id, "entity is not a creature");
        }
        let world_id = world.world_id();
        let payload = DomainEvent::CreatureDespawned {
            world_id,
            entity_id,
        };
        let accepted = self.commit(action_id, world_id, payload)?;
        Ok(ActionResult::Accepted(accepted))
    }

    #[allow(clippy::too_many_lines)]
    fn resolve_attack(
        &mut self,
        action_id: ActionId,
        attacker_id: EntityId,
        target_id: EntityId,
        initiated_by: Option<PlayerId>,
    ) -> NexusResult<ActionResult> {
        if attacker_id == target_id {
            return self.reject(action_id, "cannot attack self");
        }
        if let Some(rejected) = self.require_control(initiated_by, attacker_id) {
            return Ok(rejected);
        }
        let Some(world) = self.state.as_ref() else {
            return self.reject(action_id, "world does not exist");
        };
        let Some(attacker) = world.entities.get(&attacker_id) else {
            return self.reject(action_id, "attacker does not exist");
        };
        let Some(target) = world.entities.get(&target_id) else {
            return self.reject(action_id, "target does not exist");
        };
        if attacker.boundary_id != target.boundary_id {
            return self.reject(action_id, "target is out of range");
        }
        let can_fight = matches!(
            (attacker.kind, target.kind),
            (EntityKind::Creature, EntityKind::Traveler)
                | (EntityKind::Traveler, EntityKind::Creature)
        );
        if !can_fight {
            return self.reject(action_id, "invalid attack pairing");
        }
        let now = world.clock.time;
        let damage = if attacker.kind == EntityKind::Creature {
            let Some(record) = world.creature_records.get(&attacker_id) else {
                return self.reject(action_id, "creature record missing");
            };
            if let Some(last) = record.last_attack_at {
                if now.get().saturating_sub(last.get()) < WOLF_ATTACK_COOLDOWN {
                    return self.reject(action_id, "attack on cooldown");
                }
            }
            WOLF_ATTACK_DAMAGE
        } else {
            1
        };
        let health_before = if target.kind == EntityKind::Creature {
            world
                .creature_records
                .get(&target_id)
                .map_or(0, |record| record.health)
        } else {
            world
                .health
                .get(&target_id)
                .copied()
                .unwrap_or(TRAVELER_MAX_HEALTH)
        };
        if health_before == 0 {
            return self.reject(action_id, "target is already defeated");
        }
        let health_after = health_before.saturating_sub(damage);
        let world_id = world.world_id();
        let boundary_id = attacker.boundary_id;
        let target_kind = target.kind;
        let lethal_creature = target_kind == EntityKind::Creature && health_after == 0;
        let definition_id = world.creature_records.get(&target_id).map_or_else(
            || CREATURE_FOREST_WOLF.into(),
            |record| record.definition_id.clone(),
        );
        let spawn_boundary = world
            .creature_records
            .get(&target_id)
            .map_or(boundary_id, |record| record.spawn_boundary_id);
        let mut payloads = vec![
            DomainEvent::AttackResolved {
                world_id,
                attacker_id,
                target_id,
                boundary_id,
                damage,
            },
            DomainEvent::DamageApplied {
                world_id,
                target_id,
                attacker_id,
                damage,
                health_after,
            },
        ];
        if lethal_creature {
            let loot_id = EntityId::new(self.allocate_entity_id());
            let schedule_id = ScheduleId::new(self.allocate_schedule_id());
            let respawn_entity_id = EntityId::new(self.allocate_entity_id());
            let due_at = WorldTime::new(now.get() + WOLF_RESPAWN_DELAY);
            payloads.push(DomainEvent::CreatureDied {
                world_id,
                entity_id: target_id,
                killer_id: attacker_id,
                boundary_id,
            });
            payloads.push(DomainEvent::LootGenerated {
                world_id,
                batch_id: loot_id,
                name: "pelt".into(),
                holder_id: attacker_id,
                boundary_id,
                source_creature_id: target_id,
            });
            payloads.push(DomainEvent::CreatureDespawned {
                world_id,
                entity_id: target_id,
            });
            payloads.push(DomainEvent::CreatureRespawnScheduled {
                world_id,
                schedule_id,
                definition_id,
                boundary_id: spawn_boundary,
                entity_id: respawn_entity_id,
                due_at,
            });
        }
        let accepted = self.commit_many(action_id, world_id, payloads)?;
        Ok(ActionResult::Accepted(accepted))
    }

    /// Ensures the Builders Guild reputation policy exists.
    pub fn ensure_builders_guild_policy(&mut self) -> NexusResult<()> {
        let Some(state) = self.state.as_ref() else {
            return Ok(());
        };
        if state.reputation_policies.contains_key("builders_guild") {
            return Ok(());
        }
        let action_id = self.next_action_id();
        match self.submit(Action::RegisterBuildersGuildPolicy { action_id })? {
            ActionResult::Accepted(_) | ActionResult::Duplicate(_) => Ok(()),
            ActionResult::Rejected { reason } => Err(NexusError::Persistence(format!(
                "register builders guild rejected: {reason}"
            ))),
        }
    }

    /// Projects reputation for a subject under a named policy (derived, not a score).
    #[must_use]
    pub fn project_reputation(
        &self,
        policy_id: &str,
        subject_id: EntityId,
    ) -> Option<ReputationProjection> {
        let policy = self
            .state
            .as_ref()?
            .reputation_policies
            .get(policy_id)?
            .clone();
        let mut evidence_ids = Vec::new();
        let mut score = 0_i32;
        let mut saw_any = false;
        for event in self.events() {
            match &event.payload {
                DomainEvent::CraftingProcessCompleted { initiator_id, .. }
                    if *initiator_id == subject_id =>
                {
                    saw_any = true;
                    score += policy.complete_weight;
                    evidence_ids.push(event.id);
                }
                DomainEvent::CraftingProcessCancelled { initiator_id, .. }
                    if *initiator_id == subject_id =>
                {
                    saw_any = true;
                    score += policy.cancel_weight;
                    evidence_ids.push(event.id);
                }
                DomainEvent::DebtDefaulted { debtor_id, .. } if *debtor_id == subject_id => {
                    saw_any = true;
                    score += policy.debt_default_weight;
                    evidence_ids.push(event.id);
                }
                _ => {}
            }
        }
        let stance = if !saw_any {
            ReputationStance::Unknown
        } else if score > 0 {
            ReputationStance::Positive
        } else if score < 0 {
            ReputationStance::Negative
        } else {
            ReputationStance::Insufficient
        };
        Some(ReputationProjection {
            subject_id,
            policy_id: policy.policy_id,
            policy_version: policy.version,
            context: policy.context,
            stance,
            evidence_event_ids: evidence_ids,
        })
    }

    fn resolve_plant_sapling(
        &mut self,
        action_id: ActionId,
        name: String,
    ) -> NexusResult<ActionResult> {
        if name.trim().is_empty() {
            return self.reject(action_id, "sapling name must not be empty");
        }
        let Some(world) = self.state.as_ref() else {
            return self.reject(action_id, "world does not exist");
        };
        let Some(forest) = world.boundary_by_name("forest") else {
            return self.reject(action_id, "forest boundary missing");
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
            completes_schedule_id: None,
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
            return self.reject(action_id, "world does not exist");
        };
        let Some(entity) = world.entities.get(&entity_id) else {
            return self.reject(action_id, "entity does not exist");
        };
        if entity.kind != EntityKind::Sapling {
            return self.reject(action_id, "entity is not a sapling");
        }

        let world_id = world.world_id();
        let payload = DomainEvent::SaplingCut {
            world_id,
            entity_id,
        };
        let accepted = self.commit(action_id, world_id, payload)?;
        Ok(ActionResult::Accepted(accepted))
    }

    #[allow(clippy::too_many_lines)]
    fn resolve_advance_time(
        &mut self,
        action_id: ActionId,
        target: WorldTime,
    ) -> NexusResult<ActionResult> {
        let Some(world) = self.state.as_ref() else {
            return self.reject(action_id, "world does not exist");
        };
        if target <= world.clock.time {
            return self.reject(action_id, "target time must be in the future");
        }

        let world_id = world.world_id();
        let stream_id = self.store.stream_id();
        let mut expected_revision = self.store.revision();
        let mut working = self.state.clone();
        let mut events = Vec::new();
        let mut outcomes = Vec::new();
        let mut event_ids = Vec::new();

        let advance_event = self.build_record(
            action_id,
            world_id,
            stream_id,
            expected_revision + 1,
            target,
            DomainEvent::WorldTimeAdvanced {
                world_id,
                to: target,
            },
        );
        expected_revision += 1;
        apply_event(&mut working, &advance_event)?;
        event_ids.push(advance_event.id);
        events.push(advance_event);
        outcomes.push(PersistedActionOutcome::Accepted {
            action_id,
            event_ids: event_ids.clone(),
        });

        let due = self.pending_due_schedules(world_id, target)?;

        let mut evaluation_results = Vec::new();
        for schedule in due {
            let evaluation_action = ActionId::new(self.allocate_action_id());
            let payload = evaluate_schedule(working.as_ref(), world_id, &schedule, target);
            let harvested_boundary = match &payload {
                DomainEvent::TreeHarvested { boundary_id, .. } => Some(*boundary_id),
                _ => None,
            };
            let record = self.build_record(
                evaluation_action,
                world_id,
                stream_id,
                expected_revision + 1,
                target,
                payload,
            );
            expected_revision += 1;
            apply_event(&mut working, &record)?;
            let eval_event_id = record.id;
            event_ids.push(eval_event_id);
            events.push(record);
            outcomes.push(PersistedActionOutcome::Accepted {
                action_id: evaluation_action,
                event_ids: vec![eval_event_id],
            });
            evaluation_results.push((
                evaluation_action,
                ActionResult::Accepted(AcceptedAction {
                    event_ids: vec![eval_event_id],
                }),
            ));

            if let Some(boundary_id) = harvested_boundary {
                let regrowth_action = ActionId::new(self.allocate_action_id());
                let schedule_id = ScheduleId::new(self.allocate_schedule_id());
                let sapling_id = EntityId::new(self.allocate_entity_id());
                let maturation_schedule_id = ScheduleId::new(self.allocate_schedule_id());
                let due_at = WorldTime::new(target.get() + FOREST_REGROWTH_DELAY);
                let name = format!("oak-{}", sapling_id.get());
                let regrowth = DomainEvent::ForestRegrowthScheduled {
                    world_id,
                    schedule_id,
                    boundary_id,
                    sapling_id,
                    maturation_schedule_id,
                    name,
                    due_at,
                };
                let record = self.build_record(
                    regrowth_action,
                    world_id,
                    stream_id,
                    expected_revision + 1,
                    target,
                    regrowth,
                );
                expected_revision += 1;
                apply_event(&mut working, &record)?;
                let regrowth_event_id = record.id;
                event_ids.push(regrowth_event_id);
                events.push(record);
                outcomes.push(PersistedActionOutcome::Accepted {
                    action_id: regrowth_action,
                    event_ids: vec![regrowth_event_id],
                });
                evaluation_results.push((
                    regrowth_action,
                    ActionResult::Accepted(AcceptedAction {
                        event_ids: vec![regrowth_event_id],
                    }),
                ));
            }
        }

        // Fix primary action outcome to include all event ids.
        outcomes[0] = PersistedActionOutcome::Accepted {
            action_id,
            event_ids: event_ids.clone(),
        };

        self.persist_and_apply(events, outcomes, working)?;
        for (evaluation_action, result) in evaluation_results {
            self.action_results.insert(evaluation_action, result);
        }
        Ok(ActionResult::Accepted(AcceptedAction { event_ids }))
    }

    fn resolve_cancel_schedule(
        &mut self,
        action_id: ActionId,
        schedule_id: ScheduleId,
    ) -> NexusResult<ActionResult> {
        let Some(world) = self.state.as_ref() else {
            return self.reject(action_id, "world does not exist");
        };
        if !world.schedules.contains_key(&schedule_id) {
            return self.reject(action_id, "schedule does not exist");
        }
        if let Some(journal) = &self.journal {
            match journal.get_schedule(schedule_id)? {
                Some(schedule) if schedule.status.is_pending() => {}
                Some(_) => return self.reject(action_id, "schedule is not pending"),
                None => {
                    return Err(NexusError::Invariant(
                        "pending state schedule missing from durable repository",
                    ));
                }
            }
        }
        let world_id = world.world_id();
        let accepted = self.commit(
            action_id,
            world_id,
            DomainEvent::ScheduleCancelled {
                world_id,
                schedule_id,
            },
        )?;
        Ok(ActionResult::Accepted(accepted))
    }

    fn pending_due_schedules(
        &self,
        world_id: WorldId,
        as_of: WorldTime,
    ) -> NexusResult<Vec<ScheduleRecord>> {
        if let Some(journal) = &self.journal {
            let durable = journal.due_schedules(world_id, as_of)?;
            return Ok(durable
                .into_iter()
                .filter(|schedule| schedule.status == ScheduleStatus::Pending)
                .map(|schedule| schedule.as_pending_record())
                .collect());
        }
        Ok(self
            .state
            .as_ref()
            .map(|state| {
                state
                    .schedules
                    .values()
                    .filter(|schedule| schedule.due_at <= as_of)
                    .cloned()
                    .collect()
            })
            .unwrap_or_default())
    }

    fn reject(&mut self, action_id: ActionId, reason: &'static str) -> NexusResult<ActionResult> {
        if let Some(journal) = &mut self.journal {
            journal.persist_action_outcome(&PersistedActionOutcome::Rejected {
                action_id,
                reason: reason.into(),
            })?;
        }
        Ok(ActionResult::rejected(reason))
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

    fn commit_many(
        &mut self,
        action_id: ActionId,
        world_id: WorldId,
        payloads: Vec<DomainEvent>,
    ) -> NexusResult<AcceptedAction> {
        let world_time = self.next_event_time();
        let stream_id = self.store.stream_id();
        let mut next_state = self.state.clone();
        let mut events = Vec::new();
        let mut event_ids = Vec::new();
        let mut revision = self.store.revision();
        for payload in payloads {
            revision += 1;
            let record = self.build_record(
                action_id, world_id, stream_id, revision, world_time, payload,
            );
            apply_event(&mut next_state, &record)?;
            event_ids.push(record.id);
            events.push(record);
        }
        self.persist_and_apply(
            events,
            vec![PersistedActionOutcome::Accepted {
                action_id,
                event_ids: event_ids.clone(),
            }],
            next_state,
        )?;
        info!(%action_id, %world_time, count = event_ids.len(), "events committed");
        Ok(AcceptedAction { event_ids })
    }

    fn commit_at(
        &mut self,
        action_id: ActionId,
        world_id: WorldId,
        payload: DomainEvent,
        world_time: WorldTime,
    ) -> NexusResult<AcceptedAction> {
        let stream_id = self.store.stream_id();
        let record = self.build_record(
            action_id,
            world_id,
            stream_id,
            self.store.next_revision(),
            world_time,
            payload,
        );
        let event_id = record.id;
        let mut next_state = self.state.clone();
        apply_event(&mut next_state, &record)?;
        self.persist_and_apply(
            vec![record],
            vec![PersistedActionOutcome::Accepted {
                action_id,
                event_ids: vec![event_id],
            }],
            next_state,
        )?;
        info!(%event_id, %action_id, %world_time, "event committed");
        Ok(AcceptedAction {
            event_ids: vec![event_id],
        })
    }

    fn persist_and_apply(
        &mut self,
        events: Vec<EventRecord>,
        outcomes: Vec<PersistedActionOutcome>,
        next_state: Option<WorldState>,
    ) -> NexusResult<()> {
        let expected = self.store.revision();
        let client_action = self
            .pending_client_action
            .take()
            .map(|pending| {
                let outcome = outcomes
                    .first()
                    .map_or(StoredActionOutcome::Accepted, |o| match o {
                        PersistedActionOutcome::Accepted { .. } => StoredActionOutcome::Accepted,
                        PersistedActionOutcome::Rejected { reason, .. } => {
                            StoredActionOutcome::Rejected {
                                reason: reason.clone(),
                            }
                        }
                    });
                let outcome_json = serde_json::to_string(&outcome).map_err(|error| {
                    NexusError::Persistence(format!("serialize client outcome: {error}"))
                })?;
                Ok(ClientActionBinding {
                    player_id: pending.player_id.get(),
                    client_action_id: pending.client_action_id,
                    observer_id: pending.observer_id.get(),
                    payload_hash: pending.payload_hash,
                    internal_action_id: events
                        .first()
                        .map(|e| e.action_id.get())
                        .unwrap_or_default(),
                    outcome_json,
                })
            })
            .transpose()?;
        let committed = if let Some(journal) = &mut self.journal {
            journal.append_batch(AppendBatch {
                events: events.clone(),
                action_outcomes: outcomes,
                expected_stream_revision: Some(expected),
                client_action,
            })?
        } else {
            let mut assigned = events;
            let mut position = expected;
            for record in &mut assigned {
                position += 1;
                record.commit_position = position;
                if record.recorded_at_ms == 0 {
                    record.recorded_at_ms = now_ms();
                }
            }
            assigned
        };
        self.store.append_all(committed)?;
        self.state = next_state;
        Ok(())
    }

    fn build_record(
        &mut self,
        action_id: ActionId,
        world_id: WorldId,
        stream_id: StreamId,
        stream_revision: u64,
        world_time: WorldTime,
        payload: DomainEvent,
    ) -> EventRecord {
        EventRecord::new(
            EventId::new(self.allocate_event_id()),
            action_id,
            world_id,
            stream_id,
            stream_revision,
            0,
            world_time,
            now_ms(),
            payload,
        )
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

    fn allocate_action_id(&mut self) -> u64 {
        let value = self.next_action_id;
        self.next_action_id += 1;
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

    fn allocate_player_id(&mut self) -> u64 {
        let value = self.next_player_id;
        self.next_player_id += 1;
        value
    }

    fn allocate_persona_id(&mut self) -> u64 {
        let value = self.next_persona_id;
        self.next_persona_id += 1;
        value
    }

    fn allocate_schedule_id(&mut self) -> u64 {
        let value = self.next_schedule_id;
        self.next_schedule_id += 1;
        value
    }

    fn allocate_snapshot_id(&mut self) -> u64 {
        let value = self.next_snapshot_id;
        self.next_snapshot_id += 1;
        value
    }
}

impl Default for Runtime {
    fn default() -> Self {
        Self::new()
    }
}

#[allow(clippy::too_many_lines)]
fn evaluate_schedule(
    world: Option<&WorldState>,
    world_id: WorldId,
    schedule: &nexus_domain::ScheduleRecord,
    now: WorldTime,
) -> DomainEvent {
    match &schedule.kind {
        ScheduleKind::MatureSapling { sapling_id } => {
            let Some(world) = world else {
                return DomainEvent::ScheduleVoided {
                    world_id,
                    schedule_id: schedule.id,
                    reason: "world missing".into(),
                };
            };
            match world.entities.get(sapling_id) {
                Some(entity) if entity.kind == EntityKind::Sapling => DomainEvent::SaplingMatured {
                    world_id,
                    entity_id: *sapling_id,
                    schedule_id: schedule.id,
                },
                _ => DomainEvent::ScheduleVoided {
                    world_id,
                    schedule_id: schedule.id,
                    reason: "sapling no longer present".into(),
                },
            }
        }
        ScheduleKind::CompleteCraftingProcess {
            process_id,
            shelter_id,
            initiator_id,
            consumed_batch_id,
            recipe_id,
        } => {
            let Some(world) = world else {
                return DomainEvent::ScheduleVoided {
                    world_id,
                    schedule_id: schedule.id,
                    reason: "world missing".into(),
                };
            };
            match world.entities.get(process_id) {
                Some(entity) if entity.kind == EntityKind::CraftingProcess => {
                    let prior = world.practice_count(*initiator_id, recipe_id);
                    DomainEvent::CraftingProcessCompleted {
                        world_id,
                        process_id: *process_id,
                        schedule_id: schedule.id,
                        shelter_id: *shelter_id,
                        initiator_id: *initiator_id,
                        consumed_batch_id: *consumed_batch_id,
                        recipe_id: recipe_id.clone(),
                        boundary_id: entity.boundary_id,
                        quality: shelter_quality_from_practice(prior),
                    }
                }
                _ => DomainEvent::ScheduleVoided {
                    world_id,
                    schedule_id: schedule.id,
                    reason: "crafting process no longer present".into(),
                },
            }
        }
        ScheduleKind::CompleteHarvest {
            process_id,
            tree_id,
            harvester_id,
            wood_batch_id,
        } => {
            let Some(world) = world else {
                return DomainEvent::ScheduleVoided {
                    world_id,
                    schedule_id: schedule.id,
                    reason: "world missing".into(),
                };
            };
            let process_ok = world
                .entities
                .get(process_id)
                .is_some_and(|entity| entity.kind == EntityKind::HarvestProcess);
            let tree_ok = world
                .entities
                .get(tree_id)
                .is_some_and(|entity| entity.kind == EntityKind::Tree);
            if process_ok && tree_ok {
                let boundary_id = world.entities.get(tree_id).expect("tree").boundary_id;
                DomainEvent::TreeHarvested {
                    world_id,
                    tree_id: *tree_id,
                    wood_batch_id: *wood_batch_id,
                    harvester_id: *harvester_id,
                    boundary_id,
                    quantity: 1,
                    process_id: Some(*process_id),
                    schedule_id: Some(schedule.id),
                }
            } else {
                DomainEvent::ScheduleVoided {
                    world_id,
                    schedule_id: schedule.id,
                    reason: "harvest process or tree no longer present".into(),
                }
            }
        }
        ScheduleKind::RegrowForest {
            boundary_id,
            sapling_id,
            maturation_schedule_id,
            name,
        } => {
            let Some(world) = world else {
                return DomainEvent::ScheduleVoided {
                    world_id,
                    schedule_id: schedule.id,
                    reason: "world missing".into(),
                };
            };
            if !world.boundaries.contains_key(boundary_id) {
                return DomainEvent::ScheduleVoided {
                    world_id,
                    schedule_id: schedule.id,
                    reason: "regrowth boundary missing".into(),
                };
            }
            if world.contains_entity(*sapling_id) {
                return DomainEvent::ScheduleVoided {
                    world_id,
                    schedule_id: schedule.id,
                    reason: "reserved sapling identity already exists".into(),
                };
            }
            DomainEvent::SaplingPlanted {
                world_id,
                entity_id: *sapling_id,
                name: name.clone(),
                boundary_id: *boundary_id,
                schedule_id: *maturation_schedule_id,
                matures_at: WorldTime::new(now.get() + SAPLING_MATURATION_DELAY),
                completes_schedule_id: Some(schedule.id),
            }
        }
        ScheduleKind::DebtDue {
            debt_id,
            debtor_id,
            creditor_id,
            owed_batch_id,
        } => {
            let Some(world) = world else {
                return DomainEvent::ScheduleVoided {
                    world_id,
                    schedule_id: schedule.id,
                    reason: "world missing".into(),
                };
            };
            match world.entities.get(debt_id) {
                Some(entity) if entity.kind == EntityKind::Debt => DomainEvent::DebtDefaulted {
                    world_id,
                    debt_id: *debt_id,
                    schedule_id: schedule.id,
                    debtor_id: *debtor_id,
                    creditor_id: *creditor_id,
                    owed_batch_id: *owed_batch_id,
                },
                _ => DomainEvent::ScheduleVoided {
                    world_id,
                    schedule_id: schedule.id,
                    reason: "debt no longer present".into(),
                },
            }
        }
        ScheduleKind::CreatureRespawn {
            definition_id,
            boundary_id,
            entity_id,
        } => {
            let Some(world) = world else {
                return DomainEvent::ScheduleVoided {
                    world_id,
                    schedule_id: schedule.id,
                    reason: "world missing".into(),
                };
            };
            if !world.boundaries.contains_key(boundary_id) {
                return DomainEvent::ScheduleVoided {
                    world_id,
                    schedule_id: schedule.id,
                    reason: "respawn boundary missing".into(),
                };
            }
            if world.contains_entity(*entity_id) {
                return DomainEvent::ScheduleVoided {
                    world_id,
                    schedule_id: schedule.id,
                    reason: "reserved creature identity already exists".into(),
                };
            }
            if definition_id != CREATURE_FOREST_WOLF {
                return DomainEvent::ScheduleVoided {
                    world_id,
                    schedule_id: schedule.id,
                    reason: "unknown creature definition".into(),
                };
            }
            DomainEvent::CreatureSpawned {
                world_id,
                entity_id: *entity_id,
                definition_id: definition_id.clone(),
                name: "wolf".into(),
                boundary_id: *boundary_id,
                max_health: WOLF_MAX_HEALTH,
                completes_schedule_id: Some(schedule.id),
            }
        }
    }
}

fn action_result_from_persisted(outcome: &PersistedActionOutcome) -> ActionResult {
    match outcome {
        PersistedActionOutcome::Accepted { event_ids, .. } => {
            ActionResult::Accepted(AcceptedAction {
                event_ids: event_ids.clone(),
            })
        }
        PersistedActionOutcome::Rejected { reason, .. } => ActionResult::Rejected {
            reason: reason.clone(),
        },
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| {
            u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
        })
}

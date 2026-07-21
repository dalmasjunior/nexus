//! Authoritative Nexus runtime orchestration.
//!
//! Milestones 1–12: EARST, durability, Player control, crafting, reputation, market.

#![forbid(unsafe_code)]

mod agents;
mod resolution;
mod result;

pub use agents::AgentController;
pub use nexus_persistence::{StoredActionOutcome, StoredObserver};
pub use resolution::{PendingClientAction, Runtime};
pub use result::{AcceptedAction, ActionResult};

use nexus_core::NexusResult;
use nexus_domain::{Action, WorldState};

/// Crate identity used by dependents to verify workspace linkage.
pub const CRATE_NAME: &str = "nexus-runtime";

/// Returns the foundational crate names linked into the runtime graph.
#[must_use]
pub fn linked_crates() -> [&'static str; 4] {
    [
        nexus_core::CRATE_NAME,
        nexus_events::CRATE_NAME,
        nexus_domain::CRATE_NAME,
        CRATE_NAME,
    ]
}

/// Submits an Action to a Runtime and returns the authoritative result.
pub fn submit(runtime: &mut Runtime, action: Action) -> NexusResult<ActionResult> {
    runtime.submit(action)
}

/// Rebuilds State from the Runtime Event history.
pub fn rebuild(runtime: &Runtime) -> NexusResult<WorldState> {
    runtime.rebuild()
}

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_core::{
        AccountId, ActionId, BoundaryId, EntityId, PlayerId, Revision, WorldId, WorldTime,
    };
    use nexus_domain::{
        Action, CREATURE_FOREST_WOLF, CatchUpPolicy, DEBT_DUE_DELAY, EntityKind,
        FOREST_REGROWTH_DELAY, HARVEST_DELAY, RECIPE_SHELTER_V1, ReputationStance,
        SAPLING_MATURATION_DELAY, SHELTER_BUILD_DELAY, ScheduleKind, ScheduleStatus,
        WOLF_ATTACK_COOLDOWN, WOLF_MAX_HEALTH, WOLF_RESPAWN_DELAY,
    };
    use nexus_events::{
        EVENT_ATTACK_RESOLVED, EVENT_CRAFTING_PROCESS_CANCELLED, EVENT_CRAFTING_PROCESS_COMPLETED,
        EVENT_CRAFTING_PROCESS_STARTED, EVENT_CREATURE_DESPAWNED, EVENT_CREATURE_DIED,
        EVENT_CREATURE_RESPAWN_SCHEDULED, EVENT_CREATURE_SPAWNED, EVENT_DAMAGE_APPLIED,
        EVENT_DEBT_CREATED, EVENT_DEBT_DEFAULTED, EVENT_DEBT_REPAID, EVENT_ENTITY_CONTROL_GRANTED,
        EVENT_ENTITY_CONTROL_REVOKED, EVENT_ENTITY_CREATED, EVENT_ENTITY_MOVED,
        EVENT_EXCHANGE_COMPLETED, EVENT_HOLDING_TRANSFERRED, EVENT_LOOT_GENERATED,
        EVENT_OFFER_ACCEPTED, EVENT_OFFER_CREATED, EVENT_PLAYER_CREATED,
        EVENT_RECIPE_KNOWLEDGE_ACQUIRED, EVENT_SAPLING_MATURED, EVENT_SAPLING_PLANTED,
        EVENT_SCHEDULE_CANCELLED, EVENT_SCHEDULE_VOIDED, EVENT_TREE_HARVESTED, EVENT_WORLD_CREATED,
        EVENT_WORLD_TIME_ADVANCED,
    };

    #[test]
    fn create_world_and_entity_through_actions() {
        let mut runtime = Runtime::new();
        assert!(
            runtime
                .submit(Action::CreateWorld {
                    action_id: ActionId::new(1),
                    name: "seed".into(),
                })
                .expect("world")
                .is_accepted()
        );
        assert!(
            runtime
                .submit(Action::CreateEntity {
                    action_id: ActionId::new(2),
                    name: "traveler".into(),
                })
                .expect("entity")
                .is_accepted()
        );
        assert_eq!(runtime.world_id(), Some(WorldId::new(1)));
        assert_eq!(
            runtime
                .events()
                .iter()
                .map(nexus_events::EventRecord::type_name)
                .collect::<Vec<_>>(),
            [EVENT_WORLD_CREATED, EVENT_ENTITY_CREATED]
        );
    }

    #[test]
    fn valid_movement_updates_location_and_replays() {
        let mut runtime = Runtime::bootstrap_playable("seed", "traveler").expect("boot");
        let revision = runtime.state().expect("state").revision;
        let moved = runtime
            .submit(Action::MoveEntity {
                action_id: ActionId::new(10),
                entity_id: EntityId::new(1),
                to_boundary_id: BoundaryId::new(2),
                expected_revision: revision,
                initiated_by: None,
            })
            .expect("move");
        assert!(moved.is_accepted());
        assert_eq!(
            runtime.state().expect("state").entities[&EntityId::new(1)].boundary_id,
            BoundaryId::new(2)
        );
        assert!(
            runtime
                .events()
                .iter()
                .any(|event| event.type_name() == EVENT_ENTITY_MOVED)
        );
        assert_eq!(
            &runtime.rebuild().expect("rebuild"),
            runtime.state().expect("state")
        );
    }

    #[test]
    fn sapling_matures_when_time_advances_without_client() {
        let mut runtime = Runtime::bootstrap_playable("seed", "traveler").expect("boot");
        assert!(
            runtime
                .events()
                .iter()
                .any(|event| event.type_name() == EVENT_SAPLING_PLANTED)
        );
        let sapling_id = EntityId::new(2);
        assert_eq!(
            runtime.state().expect("state").entities[&sapling_id].kind,
            EntityKind::Sapling
        );

        let current = runtime.state().expect("state").clock.time;
        let target = WorldTime::new(current.get() + SAPLING_MATURATION_DELAY);
        let advanced = runtime
            .submit(Action::AdvanceTime {
                action_id: ActionId::new(20),
                target,
            })
            .expect("advance");
        assert!(advanced.is_accepted());
        assert!(
            runtime
                .events()
                .iter()
                .any(|event| event.type_name() == EVENT_WORLD_TIME_ADVANCED)
        );
        assert!(
            runtime
                .events()
                .iter()
                .any(|event| event.type_name() == EVENT_SAPLING_MATURED)
        );
        let state = runtime.state().expect("state");
        assert_eq!(state.entities[&sapling_id].kind, EntityKind::Tree);
        assert!(state.schedules.is_empty());
        assert_eq!(&runtime.rebuild().expect("rebuild"), state);
    }

    #[test]
    fn cutting_sapling_voids_schedule_on_reevaluation() {
        let mut runtime = Runtime::bootstrap_playable("seed", "traveler").expect("boot");
        let sapling_id = EntityId::new(2);
        assert!(
            runtime
                .submit(Action::CutSapling {
                    action_id: ActionId::new(21),
                    entity_id: sapling_id,
                })
                .expect("cut")
                .is_accepted()
        );

        let current = runtime.state().expect("state").clock.time;
        let target = WorldTime::new(current.get() + SAPLING_MATURATION_DELAY);
        runtime
            .submit(Action::AdvanceTime {
                action_id: ActionId::new(22),
                target,
            })
            .expect("advance");

        assert!(
            runtime
                .events()
                .iter()
                .any(|event| event.type_name() == EVENT_SCHEDULE_VOIDED)
        );
        let state = runtime.state().expect("state");
        assert!(!state.entities.contains_key(&sapling_id));
        assert!(state.schedules.is_empty());
        assert_eq!(&runtime.rebuild().expect("rebuild"), state);
    }

    #[test]
    fn duplicate_advance_does_not_reevaluate_schedules() {
        let mut runtime = Runtime::bootstrap_playable("seed", "traveler").expect("boot");
        let current = runtime.state().expect("state").clock.time;
        let target = WorldTime::new(current.get() + SAPLING_MATURATION_DELAY);
        let first = runtime
            .submit(Action::AdvanceTime {
                action_id: ActionId::new(30),
                target,
            })
            .expect("first");
        let second = runtime
            .submit(Action::AdvanceTime {
                action_id: ActionId::new(30),
                target,
            })
            .expect("duplicate");
        assert!(first.is_accepted());
        assert!(second.is_duplicate());
        assert_eq!(
            runtime
                .events()
                .iter()
                .filter(|event| event.type_name() == EVENT_SAPLING_MATURED)
                .count(),
            1
        );
    }

    #[test]
    fn invalid_destination_and_stale_revision_are_rejected() {
        let mut runtime = Runtime::bootstrap_playable("seed", "traveler").expect("boot");
        let revision = runtime.state().expect("state").revision;

        let unknown = runtime
            .submit(Action::MoveEntity {
                action_id: ActionId::new(40),
                entity_id: EntityId::new(1),
                to_boundary_id: BoundaryId::new(99),
                expected_revision: revision,
                initiated_by: None,
            })
            .expect("submit");
        assert!(matches!(
            unknown,
            ActionResult::Rejected { reason } if reason == "destination boundary does not exist"
        ));

        let stale = runtime
            .submit(Action::MoveEntity {
                action_id: ActionId::new(41),
                entity_id: EntityId::new(1),
                to_boundary_id: BoundaryId::new(2),
                expected_revision: Revision::new(0),
                initiated_by: None,
            })
            .expect("submit");
        assert!(matches!(
            stale,
            ActionResult::Rejected { reason } if reason == "stale revision"
        ));
    }

    #[test]
    fn durable_world_survives_restart_and_duplicate_action() {
        let dir = tempfile::TempDir::new().expect("temp");
        let path = dir.path().join("world.sqlite");
        {
            let mut runtime =
                Runtime::open_or_bootstrap_sqlite(&path, "seed", "traveler").expect("boot");
            let revision = runtime.state().expect("state").revision;
            runtime
                .submit(Action::MoveEntity {
                    action_id: ActionId::new(10),
                    entity_id: EntityId::new(1),
                    to_boundary_id: BoundaryId::new(2),
                    expected_revision: revision,
                    initiated_by: None,
                })
                .expect("move");
        }

        let mut runtime = Runtime::open_sqlite(&path).expect("reopen");
        assert_eq!(
            runtime.state().expect("state").entities[&EntityId::new(1)].boundary_id,
            BoundaryId::new(2)
        );
        let duplicate = runtime
            .submit(Action::MoveEntity {
                action_id: ActionId::new(10),
                entity_id: EntityId::new(1),
                to_boundary_id: BoundaryId::new(2),
                expected_revision: Revision::new(0),
                initiated_by: None,
            })
            .expect("duplicate");
        assert!(duplicate.is_duplicate());
        assert_eq!(
            &runtime.rebuild().expect("rebuild"),
            runtime.state().expect("state")
        );
    }

    #[test]
    fn reopen_does_not_reuse_reserved_regrowth_schedule_ids() {
        let dir = tempfile::TempDir::new().expect("temp");
        let path = dir.path().join("world.sqlite");
        {
            let mut runtime =
                Runtime::open_or_bootstrap_sqlite(&path, "seed", "traveler").expect("boot");
            runtime
                .ensure_harvestable_trees(Runtime::forest_tree_target())
                .expect("ensure trees");
            mature_bootstrap_tree(&mut runtime);
            let tree_id = runtime
                .state()
                .expect("state")
                .entities
                .values()
                .find(|entity| entity.kind == EntityKind::Tree)
                .expect("tree")
                .id;
            let revision = runtime.state().expect("state").revision;
            let move_id = runtime.next_action_id();
            assert!(
                runtime
                    .submit(Action::MoveEntity {
                        action_id: move_id,
                        entity_id: EntityId::new(1),
                        to_boundary_id: BoundaryId::new(2),
                        expected_revision: revision,
                        initiated_by: None,
                    })
                    .expect("move")
                    .is_accepted()
            );
            let harvest_id = runtime.next_action_id();
            assert!(
                runtime
                    .submit(Action::HarvestTree {
                        action_id: harvest_id,
                        tree_id,
                        harvester_id: EntityId::new(1),
                        initiated_by: None,
                    })
                    .expect("harvest")
                    .is_accepted()
            );
            let now = runtime.state().expect("state").clock.time.get();
            let finish_id = runtime.next_action_id();
            assert!(
                runtime
                    .submit(Action::AdvanceTime {
                        action_id: finish_id,
                        target: WorldTime::new(now + HARVEST_DELAY),
                    })
                    .expect("finish harvest")
                    .is_accepted()
            );
            assert!(
                runtime
                    .state()
                    .expect("state")
                    .schedules
                    .values()
                    .any(|schedule| matches!(schedule.kind, ScheduleKind::RegrowForest { .. })),
                "harvest should reserve regrowth schedule identities"
            );
        }

        let mut runtime = Runtime::open_sqlite(&path).expect("reopen");
        runtime
            .ensure_harvestable_trees(Runtime::forest_tree_target())
            .expect("ensure after reopen must not collide with reserved schedule ids");
        let plant_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::PlantSapling {
                    action_id: plant_id,
                    name: "oak-reopen".into(),
                })
                .expect("plant")
                .is_accepted(),
            "new plant after reopen must allocate a free schedule identity"
        );
    }

    #[test]
    fn crash_before_commit_leaves_journal_unchanged() {
        let dir = tempfile::TempDir::new().expect("temp");
        let path = dir.path().join("world.sqlite");
        {
            let runtime =
                Runtime::open_or_bootstrap_sqlite(&path, "seed", "traveler").expect("boot");
            assert_eq!(runtime.events().len(), 3);
        }
        let runtime = Runtime::open_sqlite(&path).expect("reopen");
        assert_eq!(runtime.events().len(), 3);
        assert_eq!(
            runtime.state().expect("state").entities[&EntityId::new(1)].boundary_id,
            BoundaryId::new(1)
        );
    }

    #[test]
    fn snapshot_plus_tail_matches_full_replay_hash() {
        use nexus_domain::canonical_state_hash;
        use nexus_persistence::SqliteEventJournal;

        let dir = tempfile::TempDir::new().expect("temp");
        let path = dir.path().join("world.sqlite");
        {
            let mut runtime =
                Runtime::open_or_bootstrap_sqlite(&path, "seed", "traveler").expect("boot");
            let revision = runtime.state().expect("state").revision;
            runtime
                .submit(Action::MoveEntity {
                    action_id: ActionId::new(10),
                    entity_id: EntityId::new(1),
                    to_boundary_id: BoundaryId::new(2),
                    expected_revision: revision,
                    initiated_by: None,
                })
                .expect("move");
            runtime.create_snapshot().expect("snapshot after move");
            runtime
                .submit(Action::AdvanceTime {
                    action_id: ActionId::new(11),
                    target: WorldTime::new(
                        runtime.state().expect("state").clock.time.get() + SAPLING_MATURATION_DELAY,
                    ),
                })
                .expect("advance");
        }

        let runtime = Runtime::open_sqlite(&path).expect("reopen via snapshot");
        let from_snapshot = runtime.state().expect("state").clone();
        let from_events = runtime.rebuild().expect("full replay");
        assert_eq!(from_snapshot, from_events);
        assert_eq!(
            canonical_state_hash(&from_snapshot).expect("hash"),
            canonical_state_hash(&from_events).expect("hash")
        );

        let journal = SqliteEventJournal::open(&path).expect("journal");
        let snapshots = journal.list_snapshots(WorldId::new(1)).expect("list");
        assert!(snapshots.len() >= 2);
        assert!(!runtime.events().iter().any(|event| {
            // Snapshots must never appear as Events.
            event.type_name().contains("snapshot")
        }));
    }

    #[test]
    fn overdue_schedule_recovers_exactly_once_after_downtime() {
        use nexus_persistence::SqliteEventJournal;

        let dir = tempfile::TempDir::new().expect("temp");
        let path = dir.path().join("world.sqlite");
        let tick_ms = 1_000_u64;
        {
            let runtime =
                Runtime::open_or_bootstrap_sqlite(&path, "seed", "traveler").expect("boot");
            assert_eq!(
                runtime.state().expect("state").entities[&EntityId::new(2)].kind,
                EntityKind::Sapling
            );
            let before = runtime
                .events()
                .iter()
                .filter(|event| event.type_name() == EVENT_SAPLING_MATURED)
                .count();
            assert_eq!(before, 0);
        }

        {
            let mut journal = SqliteEventJournal::open(&path).expect("journal");
            let pending = journal
                .list_schedules(WorldId::new(1), Some(ScheduleStatus::Pending))
                .expect("pending");
            assert_eq!(pending.len(), 1);
            let (_, wall_ms) = journal
                .world_time_anchor(WorldId::new(1))
                .expect("anchor")
                .expect("present");
            // Simulate being offline long enough for maturation delay to elapse.
            let backdated = wall_ms.saturating_sub(tick_ms * (SAPLING_MATURATION_DELAY + 1));
            journal
                .backdate_world_time_anchor(WorldId::new(1), backdated)
                .expect("backdate");
        }

        let runtime = Runtime::open_sqlite_with_catch_up(
            &path,
            CatchUpPolicy::WallClock {
                tick_ms,
                max_ticks: 86_400,
            },
        )
        .expect("recover");
        assert_eq!(
            runtime.state().expect("state").entities[&EntityId::new(2)].kind,
            EntityKind::Tree
        );
        assert_eq!(
            runtime
                .events()
                .iter()
                .filter(|event| event.type_name() == EVENT_SAPLING_MATURED)
                .count(),
            1
        );

        let runtime = Runtime::open_sqlite_with_catch_up(
            &path,
            CatchUpPolicy::WallClock {
                tick_ms,
                max_ticks: 86_400,
            },
        )
        .expect("second open");
        assert_eq!(
            runtime
                .events()
                .iter()
                .filter(|event| event.type_name() == EVENT_SAPLING_MATURED)
                .count(),
            1
        );
    }

    #[test]
    fn cancel_schedule_marks_durable_status_and_skips_maturation() {
        use nexus_core::ScheduleId;
        use nexus_persistence::SqliteEventJournal;

        let dir = tempfile::TempDir::new().expect("temp");
        let path = dir.path().join("world.sqlite");
        {
            let mut runtime =
                Runtime::open_or_bootstrap_sqlite(&path, "seed", "traveler").expect("boot");
            let cancelled = runtime
                .submit(Action::CancelSchedule {
                    action_id: ActionId::new(50),
                    schedule_id: ScheduleId::new(1),
                })
                .expect("cancel");
            assert!(cancelled.is_accepted());
            assert!(runtime.state().expect("state").schedules.is_empty());
            assert!(
                runtime
                    .events()
                    .iter()
                    .any(|event| event.type_name() == EVENT_SCHEDULE_CANCELLED)
            );
        }

        let journal = SqliteEventJournal::open(&path).expect("journal");
        let schedule = journal
            .get_schedule(ScheduleId::new(1))
            .expect("get")
            .expect("present");
        assert_eq!(schedule.status, ScheduleStatus::Cancelled);

        let runtime = Runtime::open_sqlite_with_catch_up(
            &path,
            CatchUpPolicy::WallClock {
                tick_ms: 1_000,
                max_ticks: 86_400,
            },
        )
        .expect("open");
        // Even with catch-up, cancelled schedule must not mature.
        assert_eq!(
            runtime.state().expect("state").entities[&EntityId::new(2)].kind,
            EntityKind::Sapling
        );
        assert_eq!(
            runtime
                .events()
                .iter()
                .filter(|event| event.type_name() == EVENT_SAPLING_MATURED)
                .count(),
            0
        );
    }

    #[test]
    fn corrupt_snapshot_falls_back_to_earlier_or_full_replay() {
        use nexus_persistence::SqliteEventJournal;

        let dir = tempfile::TempDir::new().expect("temp");
        let path = dir.path().join("world.sqlite");
        let second_snapshot_id;
        {
            let mut runtime =
                Runtime::open_or_bootstrap_sqlite(&path, "seed", "traveler").expect("boot");
            let revision = runtime.state().expect("state").revision;
            runtime
                .submit(Action::MoveEntity {
                    action_id: ActionId::new(10),
                    entity_id: EntityId::new(1),
                    to_boundary_id: BoundaryId::new(2),
                    expected_revision: revision,
                    initiated_by: None,
                })
                .expect("move");
            second_snapshot_id = runtime.create_snapshot().expect("second snapshot");
        }

        {
            let mut journal = SqliteEventJournal::open(&path).expect("journal");
            journal
                .corrupt_snapshot_integrity(second_snapshot_id)
                .expect("corrupt");
            assert!(
                journal
                    .latest_valid_snapshot(WorldId::new(1))
                    .expect("latest")
                    .is_some()
            );
        }

        let runtime = Runtime::open_sqlite(&path).expect("recover");
        assert_eq!(
            runtime.state().expect("state").entities[&EntityId::new(1)].boundary_id,
            BoundaryId::new(2)
        );
        assert_eq!(
            &runtime.rebuild().expect("rebuild"),
            runtime.state().expect("state")
        );
    }

    #[test]
    fn player_control_grant_enables_and_revocation_blocks_move() {
        let mut runtime = Runtime::bootstrap_playable("seed", "traveler").expect("boot");
        assert!(
            runtime
                .submit(Action::CreatePlayer {
                    action_id: ActionId::new(20),
                    account_id: AccountId::new(1),
                    display_name: "alice".into(),
                })
                .expect("player")
                .is_accepted()
        );
        assert!(
            runtime
                .submit(Action::GrantEntityControl {
                    action_id: ActionId::new(21),
                    player_id: PlayerId::new(1),
                    entity_id: EntityId::new(1),
                })
                .expect("grant")
                .is_accepted()
        );
        assert!(
            runtime
                .state()
                .expect("state")
                .player_controls(PlayerId::new(1), EntityId::new(1))
        );

        let revision = runtime.state().expect("state").revision;
        assert!(
            runtime
                .submit(Action::MoveEntity {
                    action_id: ActionId::new(22),
                    entity_id: EntityId::new(1),
                    to_boundary_id: BoundaryId::new(2),
                    expected_revision: revision,
                    initiated_by: Some(PlayerId::new(1)),
                })
                .expect("move")
                .is_accepted()
        );

        assert!(
            runtime
                .submit(Action::RevokeEntityControl {
                    action_id: ActionId::new(23),
                    player_id: PlayerId::new(1),
                    entity_id: EntityId::new(1),
                })
                .expect("revoke")
                .is_accepted()
        );

        let revision = runtime.state().expect("state").revision;
        let rejected = runtime
            .submit(Action::MoveEntity {
                action_id: ActionId::new(24),
                entity_id: EntityId::new(1),
                to_boundary_id: BoundaryId::new(1),
                expected_revision: revision,
                initiated_by: Some(PlayerId::new(1)),
            })
            .expect("move without control");
        assert!(matches!(
            rejected,
            ActionResult::Rejected { reason } if reason == "player does not control entity"
        ));

        // Entity remains after control revocation.
        assert!(
            runtime
                .state()
                .expect("state")
                .contains_entity(EntityId::new(1))
        );
        assert!(
            runtime
                .events()
                .iter()
                .any(|event| event.type_name() == EVENT_PLAYER_CREATED)
        );
        assert!(
            runtime
                .events()
                .iter()
                .any(|event| event.type_name() == EVENT_ENTITY_CONTROL_GRANTED)
        );
        assert!(
            runtime
                .events()
                .iter()
                .any(|event| event.type_name() == EVENT_ENTITY_CONTROL_REVOKED)
        );
    }

    fn mature_bootstrap_tree(runtime: &mut Runtime) {
        let now = runtime.state().expect("state").clock.time.get();
        let action_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::AdvanceTime {
                    action_id,
                    target: WorldTime::new(now + SAPLING_MATURATION_DELAY),
                })
                .expect("mature")
                .is_accepted()
        );
    }

    #[test]
    fn forest_regrows_sapling_after_harvest_delay() {
        let mut runtime = Runtime::bootstrap_playable("regen", "traveler").expect("boot");
        mature_bootstrap_tree(&mut runtime);
        let tree_id = runtime
            .state()
            .expect("state")
            .entities
            .values()
            .find(|entity| entity.kind == EntityKind::Tree)
            .expect("tree")
            .id;
        let revision = runtime.state().expect("state").revision;
        let move_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::MoveEntity {
                    action_id: move_id,
                    entity_id: EntityId::new(1),
                    to_boundary_id: BoundaryId::new(2),
                    expected_revision: revision,
                    initiated_by: None,
                })
                .expect("move")
                .is_accepted()
        );
        let harvest_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::HarvestTree {
                    action_id: harvest_id,
                    tree_id,
                    harvester_id: EntityId::new(1),
                    initiated_by: None,
                })
                .expect("harvest")
                .is_accepted()
        );
        let now = runtime.state().expect("state").clock.time.get();
        let finish_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::AdvanceTime {
                    action_id: finish_id,
                    target: WorldTime::new(now + HARVEST_DELAY),
                })
                .expect("finish harvest")
                .is_accepted()
        );
        assert!(
            runtime
                .state()
                .expect("state")
                .schedules
                .values()
                .any(|schedule| matches!(schedule.kind, ScheduleKind::RegrowForest { .. })),
            "harvest should schedule forest regrowth"
        );
        let now = runtime.state().expect("state").clock.time.get();
        let regrow_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::AdvanceTime {
                    action_id: regrow_id,
                    target: WorldTime::new(now + FOREST_REGROWTH_DELAY),
                })
                .expect("regrow")
                .is_accepted()
        );
        assert!(
            runtime
                .state()
                .expect("state")
                .entities
                .values()
                .any(|entity| entity.kind == EntityKind::Sapling),
            "regrowth should plant a sapling"
        );
        let now = runtime.state().expect("state").clock.time.get();
        let mature_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::AdvanceTime {
                    action_id: mature_id,
                    target: WorldTime::new(now + SAPLING_MATURATION_DELAY),
                })
                .expect("mature regrowth")
                .is_accepted()
        );
        assert!(
            runtime
                .state()
                .expect("state")
                .entities
                .values()
                .any(|entity| entity.kind == EntityKind::Tree),
            "regrown sapling should mature into a tree"
        );
    }

    #[test]
    fn ensure_harvestable_trees_seeds_minimum_count() {
        let mut runtime = Runtime::bootstrap_playable("grove", "traveler").expect("boot");
        runtime
            .ensure_harvestable_trees(2)
            .expect("ensure two trees");
        let trees = runtime
            .state()
            .expect("state")
            .entities
            .values()
            .filter(|entity| entity.kind == EntityKind::Tree)
            .count();
        assert!(trees >= 2, "expected at least 2 trees, got {trees}");
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn creature_c1_combat_loot_and_respawn() {
        let mut runtime = Runtime::bootstrap_playable("hunt", "traveler").expect("boot");
        runtime.ensure_forest_creature().expect("spawn wolf");
        let wolf_id = runtime
            .state()
            .expect("state")
            .entities
            .values()
            .find(|entity| entity.kind == EntityKind::Creature)
            .expect("wolf")
            .id;
        assert_eq!(
            runtime
                .state()
                .expect("state")
                .creature_records
                .get(&wolf_id)
                .expect("record")
                .health,
            WOLF_MAX_HEALTH
        );
        assert!(
            runtime
                .events()
                .iter()
                .any(|event| event.type_name() == EVENT_CREATURE_SPAWNED)
        );

        let revision = runtime.state().expect("state").revision;
        let move_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::MoveEntity {
                    action_id: move_id,
                    entity_id: EntityId::new(1),
                    to_boundary_id: BoundaryId::new(2),
                    expected_revision: revision,
                    initiated_by: None,
                })
                .expect("move to forest")
                .is_accepted()
        );

        let strike_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::Attack {
                    action_id: strike_id,
                    attacker_id: EntityId::new(1),
                    target_id: wolf_id,
                    initiated_by: None,
                })
                .expect("strike")
                .is_accepted()
        );
        assert!(
            runtime
                .events()
                .iter()
                .any(|event| event.type_name() == EVENT_ATTACK_RESOLVED)
        );
        assert!(
            runtime
                .events()
                .iter()
                .any(|event| event.type_name() == EVENT_DAMAGE_APPLIED)
        );
        assert_eq!(
            runtime
                .state()
                .expect("state")
                .creature_records
                .get(&wolf_id)
                .expect("record")
                .health,
            WOLF_MAX_HEALTH - 1
        );

        // Finish the wolf (two more hits).
        for _ in 0..2 {
            let action_id = runtime.next_action_id();
            assert!(
                runtime
                    .submit(Action::Attack {
                        action_id,
                        attacker_id: EntityId::new(1),
                        target_id: wolf_id,
                        initiated_by: None,
                    })
                    .expect("finish")
                    .is_accepted()
            );
        }
        assert!(
            runtime
                .events()
                .iter()
                .any(|event| event.type_name() == EVENT_CREATURE_DIED)
        );
        assert!(
            runtime
                .events()
                .iter()
                .any(|event| event.type_name() == EVENT_LOOT_GENERATED)
        );
        assert!(
            runtime
                .events()
                .iter()
                .any(|event| event.type_name() == EVENT_CREATURE_DESPAWNED)
        );
        assert!(
            runtime
                .events()
                .iter()
                .any(|event| event.type_name() == EVENT_CREATURE_RESPAWN_SCHEDULED)
        );
        assert!(!runtime.state().expect("state").contains_entity(wolf_id));
        assert!(
            runtime
                .state()
                .expect("state")
                .batches_held_by(EntityId::new(1))
                .iter()
                .any(|batch_id| {
                    runtime
                        .state()
                        .expect("state")
                        .entities
                        .get(batch_id)
                        .is_some_and(|entity| entity.name == "pelt")
                })
        );

        let now = runtime.state().expect("state").clock.time.get();
        let respawn_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::AdvanceTime {
                    action_id: respawn_id,
                    target: WorldTime::new(now + WOLF_RESPAWN_DELAY),
                })
                .expect("respawn")
                .is_accepted()
        );
        let new_wolf_id = runtime
            .state()
            .expect("state")
            .entities
            .values()
            .find(|entity| entity.kind == EntityKind::Creature)
            .expect("respawned wolf")
            .id;
        assert_ne!(new_wolf_id, wolf_id);
        assert_eq!(
            runtime
                .state()
                .expect("state")
                .creature_records
                .get(&new_wolf_id)
                .expect("record")
                .definition_id,
            CREATURE_FOREST_WOLF
        );

        // Creature Attacks honor cooldown when system-initiated.
        let bite_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::Attack {
                    action_id: bite_id,
                    attacker_id: new_wolf_id,
                    target_id: EntityId::new(1),
                    initiated_by: None,
                })
                .expect("bite")
                .is_accepted()
        );
        let spam_id = runtime.next_action_id();
        let spam = runtime
            .submit(Action::Attack {
                action_id: spam_id,
                attacker_id: new_wolf_id,
                target_id: EntityId::new(1),
                initiated_by: None,
            })
            .expect("spam");
        assert!(matches!(
            spam,
            ActionResult::Rejected { reason } if reason.contains("cooldown")
        ));
        let _ = WOLF_ATTACK_COOLDOWN;
    }

    #[test]
    fn creature_can_move_between_connected_boundaries() {
        let mut runtime = Runtime::bootstrap_playable("prowl", "traveler").expect("boot");
        runtime.ensure_forest_creature().expect("spawn");
        let wolf_id = runtime
            .state()
            .expect("state")
            .entities
            .values()
            .find(|entity| entity.kind == EntityKind::Creature)
            .expect("wolf")
            .id;
        let revision = runtime.state().expect("state").revision;
        let move_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::MoveEntity {
                    action_id: move_id,
                    entity_id: wolf_id,
                    to_boundary_id: BoundaryId::new(1),
                    expected_revision: revision,
                    initiated_by: None,
                })
                .expect("creature move")
                .is_accepted()
        );
        assert_eq!(
            runtime
                .state()
                .expect("state")
                .entities
                .get(&wolf_id)
                .expect("wolf")
                .boundary_id,
            BoundaryId::new(1)
        );
    }

    fn harvest_and_learn(runtime: &mut Runtime) -> EntityId {
        let revision = runtime.state().expect("state").revision;
        let move_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::MoveEntity {
                    action_id: move_id,
                    entity_id: EntityId::new(1),
                    to_boundary_id: BoundaryId::new(2),
                    expected_revision: revision,
                    initiated_by: None,
                })
                .expect("move to forest")
                .is_accepted()
        );
        mature_bootstrap_tree(runtime);
        let tree_id = runtime
            .state()
            .expect("state")
            .entities
            .values()
            .find(|entity| entity.kind == EntityKind::Tree)
            .expect("tree")
            .id;
        let harvest_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::HarvestTree {
                    action_id: harvest_id,
                    tree_id,
                    harvester_id: EntityId::new(1),
                    initiated_by: None,
                })
                .expect("harvest")
                .is_accepted()
        );
        let now = runtime.state().expect("state").clock.time.get();
        let finish_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::AdvanceTime {
                    action_id: finish_id,
                    target: WorldTime::new(now + HARVEST_DELAY),
                })
                .expect("finish harvest")
                .is_accepted()
        );
        let learn_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::LearnShelterRecipe {
                    action_id: learn_id,
                    entity_id: EntityId::new(1),
                    initiated_by: None,
                })
                .expect("learn")
                .is_accepted()
        );
        runtime
            .state()
            .expect("state")
            .batches_held_by(EntityId::new(1))
            .into_iter()
            .next()
            .expect("wood")
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn crafting_slice_completes_with_provenance_and_invariants() {
        let mut runtime = Runtime::bootstrap_playable("seed", "traveler").expect("boot");
        let wood_batch_id = harvest_and_learn(&mut runtime);

        assert!(
            runtime
                .submit(Action::StartBuildShelter {
                    action_id: ActionId::new(200),
                    builder_id: EntityId::new(1),
                    wood_batch_id,
                    initiated_by: None,
                })
                .expect("start")
                .is_accepted()
        );
        let state = runtime.state().expect("state");
        assert!(!state.contains_entity(wood_batch_id));
        assert!(
            !state
                .entities
                .values()
                .any(|entity| entity.kind == EntityKind::Shelter)
        );
        assert!(
            state
                .entities
                .values()
                .any(|entity| entity.kind == EntityKind::CraftingProcess)
        );

        // Consumed materials cannot be consumed twice.
        let rejected = runtime
            .submit(Action::StartBuildShelter {
                action_id: ActionId::new(201),
                builder_id: EntityId::new(1),
                wood_batch_id,
                initiated_by: None,
            })
            .expect("reuse");
        assert!(matches!(
            rejected,
            ActionResult::Rejected { reason } if reason.contains("wood")
        ));

        let now = runtime.state().expect("state").clock.time.get();
        assert!(
            runtime
                .submit(Action::AdvanceTime {
                    action_id: ActionId::new(202),
                    target: WorldTime::new(now + SHELTER_BUILD_DELAY),
                })
                .expect("complete")
                .is_accepted()
        );

        let state = runtime.state().expect("state");
        let shelter = state
            .entities
            .values()
            .find(|entity| entity.kind == EntityKind::Shelter)
            .expect("shelter");
        assert!(
            !state
                .entities
                .values()
                .any(|entity| entity.kind == EntityKind::CraftingProcess)
        );

        let completed = runtime
            .events()
            .iter()
            .rev()
            .find(|event| event.type_name() == EVENT_CRAFTING_PROCESS_COMPLETED)
            .expect("completion event");
        match &completed.payload {
            nexus_events::DomainEvent::CraftingProcessCompleted {
                shelter_id,
                consumed_batch_id,
                recipe_id,
                initiator_id,
                quality,
                ..
            } => {
                assert_eq!(*shelter_id, shelter.id);
                assert_eq!(*consumed_batch_id, wood_batch_id);
                assert_eq!(recipe_id, RECIPE_SHELTER_V1);
                assert_eq!(*initiator_id, EntityId::new(1));
                assert_eq!(*quality, 1);
            }
            other => panic!("unexpected payload {other:?}"),
        }

        assert!(
            runtime
                .events()
                .iter()
                .any(|event| event.type_name() == EVENT_TREE_HARVESTED)
        );
        assert!(
            runtime
                .events()
                .iter()
                .any(|event| event.type_name() == EVENT_RECIPE_KNOWLEDGE_ACQUIRED)
        );
        assert!(
            runtime
                .events()
                .iter()
                .any(|event| event.type_name() == EVENT_CRAFTING_PROCESS_STARTED)
        );
    }

    #[test]
    fn crafting_cancel_does_not_restore_materials() {
        let mut runtime = Runtime::bootstrap_playable("seed", "traveler").expect("boot");
        let wood_batch_id = harvest_and_learn(&mut runtime);
        assert!(
            runtime
                .submit(Action::StartBuildShelter {
                    action_id: ActionId::new(210),
                    builder_id: EntityId::new(1),
                    wood_batch_id,
                    initiated_by: None,
                })
                .expect("start")
                .is_accepted()
        );
        let process_id = runtime
            .state()
            .expect("state")
            .entities
            .values()
            .find(|entity| entity.kind == EntityKind::CraftingProcess)
            .expect("process")
            .id;
        assert!(
            runtime
                .submit(Action::CancelCraftingProcess {
                    action_id: ActionId::new(211),
                    process_id,
                    initiated_by: None,
                })
                .expect("cancel")
                .is_accepted()
        );
        let state = runtime.state().expect("state");
        assert!(!state.contains_entity(wood_batch_id));
        assert!(!state.contains_entity(process_id));
        assert!(
            !state
                .entities
                .values()
                .any(|entity| entity.kind == EntityKind::Shelter)
        );
        assert!(
            runtime
                .events()
                .iter()
                .any(|event| event.type_name() == EVENT_CRAFTING_PROCESS_CANCELLED)
        );

        let now = runtime.state().expect("state").clock.time.get();
        assert!(
            runtime
                .submit(Action::AdvanceTime {
                    action_id: ActionId::new(212),
                    target: WorldTime::new(now + SHELTER_BUILD_DELAY),
                })
                .expect("advance")
                .is_accepted()
        );
        assert!(
            !runtime
                .state()
                .expect("state")
                .entities
                .values()
                .any(|entity| entity.kind == EntityKind::Shelter)
        );
    }

    #[test]
    fn crafting_process_survives_restart_until_completion() {
        let dir = std::env::temp_dir().join(format!(
            "nexus-craft-restart-{}-{}",
            std::process::id(),
            WorldTime::new(1).get()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("dir");
        let path = dir.join("events.sqlite");

        let wood_batch_id = {
            let mut runtime =
                Runtime::open_or_bootstrap_sqlite(&path, "seed", "traveler").expect("bootstrap");
            let wood = harvest_and_learn(&mut runtime);
            let start_id = runtime.next_action_id();
            assert!(
                runtime
                    .submit(Action::StartBuildShelter {
                        action_id: start_id,
                        builder_id: EntityId::new(1),
                        wood_batch_id: wood,
                        initiated_by: None,
                    })
                    .expect("start")
                    .is_accepted()
            );
            wood
        };

        let mut runtime = Runtime::open_sqlite(&path).expect("reopen");
        assert!(
            runtime
                .state()
                .expect("state")
                .entities
                .values()
                .any(|entity| entity.kind == EntityKind::CraftingProcess)
        );
        assert!(
            !runtime
                .state()
                .expect("state")
                .contains_entity(wood_batch_id)
        );

        let now = runtime.state().expect("state").clock.time.get();
        let complete_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::AdvanceTime {
                    action_id: complete_id,
                    target: WorldTime::new(now + SHELTER_BUILD_DELAY),
                })
                .expect("complete")
                .is_accepted()
        );
        assert!(
            runtime
                .state()
                .expect("state")
                .entities
                .values()
                .any(|entity| entity.kind == EntityKind::Shelter)
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn entity_id_by_name(runtime: &Runtime, name: &str) -> EntityId {
        runtime
            .state()
            .expect("state")
            .entities
            .values()
            .find(|entity| entity.name == name)
            .expect("named entity")
            .id
    }

    #[test]
    fn practice_raises_shelter_quality_and_teach_is_not_mastery() {
        use nexus_domain::KnowledgeSource;

        let mut runtime = Runtime::bootstrap_playable("seed", "traveler").expect("boot");
        assert!(
            runtime
                .submit(Action::CreateEntity {
                    action_id: ActionId::new(300),
                    name: "apprentice".into(),
                })
                .expect("entity")
                .is_accepted()
        );
        let apprentice = entity_id_by_name(&runtime, "apprentice");
        let wood = harvest_and_learn(&mut runtime);
        let start_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::StartBuildShelter {
                    action_id: start_id,
                    builder_id: EntityId::new(1),
                    wood_batch_id: wood,
                    initiated_by: None,
                })
                .expect("start")
                .is_accepted()
        );
        let now = runtime.state().expect("state").clock.time.get();
        let complete_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::AdvanceTime {
                    action_id: complete_id,
                    target: WorldTime::new(now + SHELTER_BUILD_DELAY),
                })
                .expect("complete")
                .is_accepted()
        );
        assert_eq!(
            runtime
                .state()
                .expect("state")
                .practice_count(EntityId::new(1), RECIPE_SHELTER_V1),
            1
        );
        let first_quality = *runtime
            .state()
            .expect("state")
            .shelter_quality
            .values()
            .next()
            .expect("quality");
        assert_eq!(first_quality, 1);

        // Teacher is in forest after harvest; move apprentice there.
        let revision = runtime.state().expect("state").revision;
        let move_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::MoveEntity {
                    action_id: move_id,
                    entity_id: apprentice,
                    to_boundary_id: BoundaryId::new(2),
                    expected_revision: revision,
                    initiated_by: None,
                })
                .expect("move apprentice")
                .is_accepted()
        );
        let teach_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::TeachShelterRecipe {
                    action_id: teach_id,
                    teacher_id: EntityId::new(1),
                    learner_id: apprentice,
                    initiated_by: None,
                })
                .expect("teach")
                .is_accepted()
        );
        let state = runtime.state().expect("state");
        assert!(state.knows_recipe(apprentice, RECIPE_SHELTER_V1));
        assert_eq!(state.practice_count(apprentice, RECIPE_SHELTER_V1), 0);
        assert!(matches!(
            state.knowledge_source.get(&(apprentice, RECIPE_SHELTER_V1.into())),
            Some(KnowledgeSource::Taught { teacher_id }) if *teacher_id == EntityId::new(1)
        ));
    }

    #[test]
    fn observe_grants_knowledge_without_practice() {
        use nexus_domain::KnowledgeSource;

        let mut runtime = Runtime::bootstrap_playable("seed", "traveler").expect("boot");
        assert!(
            runtime
                .submit(Action::CreateEntity {
                    action_id: ActionId::new(310),
                    name: "watcher".into(),
                })
                .expect("entity")
                .is_accepted()
        );
        let watcher = entity_id_by_name(&runtime, "watcher");
        let wood = harvest_and_learn(&mut runtime);
        let start_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::StartBuildShelter {
                    action_id: start_id,
                    builder_id: EntityId::new(1),
                    wood_batch_id: wood,
                    initiated_by: None,
                })
                .expect("start")
                .is_accepted()
        );
        let process_id = runtime
            .state()
            .expect("state")
            .entities
            .values()
            .find(|entity| entity.kind == EntityKind::CraftingProcess)
            .expect("process")
            .id;
        let revision = runtime.state().expect("state").revision;
        let move_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::MoveEntity {
                    action_id: move_id,
                    entity_id: watcher,
                    to_boundary_id: BoundaryId::new(2),
                    expected_revision: revision,
                    initiated_by: None,
                })
                .expect("move")
                .is_accepted()
        );
        let observe_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::ObserveShelterBuild {
                    action_id: observe_id,
                    observer_id: watcher,
                    process_id,
                    initiated_by: None,
                })
                .expect("observe")
                .is_accepted()
        );
        let state = runtime.state().expect("state");
        assert!(state.knows_recipe(watcher, RECIPE_SHELTER_V1));
        assert_eq!(state.practice_count(watcher, RECIPE_SHELTER_V1), 0);
        assert!(matches!(
            state.knowledge_source.get(&(watcher, RECIPE_SHELTER_V1.into())),
            Some(KnowledgeSource::Observed { process_id: observed }) if *observed == process_id
        ));
    }

    #[test]
    fn builders_guild_reputation_is_event_derived_and_versioned() {
        use nexus_domain::ReputationStance;

        let mut runtime = Runtime::bootstrap_playable("seed", "traveler").expect("boot");
        runtime.ensure_builders_guild_policy().expect("guild");
        let unknown = runtime
            .project_reputation("builders_guild", EntityId::new(1))
            .expect("projection");
        assert_eq!(unknown.stance, ReputationStance::Unknown);

        let wood = harvest_and_learn(&mut runtime);
        let start_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::StartBuildShelter {
                    action_id: start_id,
                    builder_id: EntityId::new(1),
                    wood_batch_id: wood,
                    initiated_by: None,
                })
                .expect("start")
                .is_accepted()
        );
        let now = runtime.state().expect("state").clock.time.get();
        let complete_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::AdvanceTime {
                    action_id: complete_id,
                    target: WorldTime::new(now + SHELTER_BUILD_DELAY),
                })
                .expect("complete")
                .is_accepted()
        );
        let positive = runtime
            .project_reputation("builders_guild", EntityId::new(1))
            .expect("projection");
        assert_eq!(positive.stance, ReputationStance::Positive);
        assert!(!positive.evidence_event_ids.is_empty());

        let note_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::RecordPrivateReputationNote {
                    action_id: note_id,
                    author_id: EntityId::new(1),
                    subject_id: EntityId::new(1),
                    label: "trusted-builder".into(),
                    initiated_by: None,
                })
                .expect("note")
                .is_accepted()
        );
        assert_eq!(
            runtime
                .state()
                .expect("state")
                .private_reputation_notes
                .len(),
            1
        );
        // Public projection still ignores private notes.
        let still = runtime
            .project_reputation("builders_guild", EntityId::new(1))
            .expect("projection");
        assert_eq!(still.stance, ReputationStance::Positive);

        let publish_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::PublishReputationPolicyVersion {
                    action_id: publish_id,
                    policy_id: "builders_guild".into(),
                    complete_weight: 0,
                    cancel_weight: 0,
                    debt_default_weight: 0,
                })
                .expect("publish")
                .is_accepted()
        );
        let v2 = runtime
            .project_reputation("builders_guild", EntityId::new(1))
            .expect("projection");
        assert_eq!(v2.policy_version, 2);
        assert_eq!(v2.stance, ReputationStance::Insufficient);
        // History unchanged: completion Event still present.
        assert!(
            runtime
                .events()
                .iter()
                .any(|event| event.type_name() == EVENT_CRAFTING_PROCESS_COMPLETED)
        );
    }

    #[test]
    fn control_transfer_moves_authorization_between_players() {
        let mut runtime = Runtime::bootstrap_playable("seed", "traveler").expect("boot");
        for (action_id, account, name) in [
            (ActionId::new(30), AccountId::new(1), "alice"),
            (ActionId::new(31), AccountId::new(2), "bob"),
        ] {
            assert!(
                runtime
                    .submit(Action::CreatePlayer {
                        action_id,
                        account_id: account,
                        display_name: name.into(),
                    })
                    .expect("player")
                    .is_accepted()
            );
        }
        assert!(
            runtime
                .submit(Action::GrantEntityControl {
                    action_id: ActionId::new(32),
                    player_id: PlayerId::new(1),
                    entity_id: EntityId::new(1),
                })
                .expect("grant")
                .is_accepted()
        );
        assert!(
            runtime
                .submit(Action::TransferEntityControl {
                    action_id: ActionId::new(33),
                    from_player_id: PlayerId::new(1),
                    to_player_id: PlayerId::new(2),
                    entity_id: EntityId::new(1),
                })
                .expect("transfer")
                .is_accepted()
        );
        let state = runtime.state().expect("state");
        assert!(!state.player_controls(PlayerId::new(1), EntityId::new(1)));
        assert!(state.player_controls(PlayerId::new(2), EntityId::new(1)));
    }

    fn move_to(runtime: &mut Runtime, entity_id: EntityId, to_boundary_id: BoundaryId) {
        let state = runtime.state().expect("state");
        let Some(entity) = state.entities.get(&entity_id) else {
            panic!("entity missing");
        };
        if entity.boundary_id == to_boundary_id {
            return;
        }
        let revision = state.revision;
        let action_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::MoveEntity {
                    action_id,
                    entity_id,
                    to_boundary_id,
                    expected_revision: revision,
                    initiated_by: None,
                })
                .expect("move")
                .is_accepted()
        );
    }

    fn harvest_wood_for(runtime: &mut Runtime, harvester_id: EntityId) -> EntityId {
        let has_tree = runtime
            .state()
            .expect("state")
            .entities
            .values()
            .any(|entity| entity.kind == EntityKind::Tree);
        let has_sapling = runtime
            .state()
            .expect("state")
            .entities
            .values()
            .any(|entity| entity.kind == EntityKind::Sapling);
        if !has_tree && !has_sapling {
            let plant_id = runtime.next_action_id();
            assert!(
                runtime
                    .submit(Action::PlantSapling {
                        action_id: plant_id,
                        name: "market-oak".into(),
                    })
                    .expect("plant")
                    .is_accepted()
            );
        }
        if !runtime
            .state()
            .expect("state")
            .entities
            .values()
            .any(|entity| entity.kind == EntityKind::Tree)
        {
            mature_bootstrap_tree(runtime);
        }
        move_to(runtime, harvester_id, BoundaryId::new(2));
        let tree_id = runtime
            .state()
            .expect("state")
            .entities
            .values()
            .find(|entity| entity.kind == EntityKind::Tree)
            .expect("tree")
            .id;
        let harvest_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::HarvestTree {
                    action_id: harvest_id,
                    tree_id,
                    harvester_id,
                    initiated_by: None,
                })
                .expect("harvest")
                .is_accepted()
        );
        let now = runtime.state().expect("state").clock.time.get();
        let finish_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::AdvanceTime {
                    action_id: finish_id,
                    target: WorldTime::new(now + HARVEST_DELAY),
                })
                .expect("finish harvest")
                .is_accepted()
        );
        runtime
            .state()
            .expect("state")
            .batches_held_by(harvester_id)
            .into_iter()
            .next()
            .expect("wood")
    }

    fn create_trader(runtime: &mut Runtime) -> EntityId {
        let create_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::CreateEntity {
                    action_id: create_id,
                    name: "trader".into(),
                })
                .expect("trader")
                .is_accepted()
        );
        runtime
            .state()
            .expect("state")
            .entities
            .values()
            .find(|entity| entity.name == "trader")
            .expect("trader entity")
            .id
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn market_barter_settles_and_rejects_double_accept() {
        let mut runtime = Runtime::bootstrap_playable("seed", "traveler").expect("boot");
        let traveler = EntityId::new(1);
        let trader = create_trader(&mut runtime);
        let offered = harvest_wood_for(&mut runtime, traveler);
        move_to(&mut runtime, traveler, BoundaryId::new(1));
        let payment = harvest_wood_for(&mut runtime, trader);
        move_to(&mut runtime, trader, BoundaryId::new(1));

        let offer_action = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::CreateBarterOffer {
                    action_id: offer_action,
                    offerer_id: traveler,
                    offered_batch_id: offered,
                    initiated_by: None,
                })
                .expect("offer")
                .is_accepted()
        );
        let offer_id = *runtime
            .state()
            .expect("state")
            .market_offers
            .keys()
            .next()
            .expect("offer");

        let accept_action = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::AcceptOffer {
                    action_id: accept_action,
                    offer_id,
                    acceptor_id: trader,
                    payment_batch_id: payment,
                    deferred: false,
                    initiated_by: None,
                })
                .expect("accept")
                .is_accepted()
        );
        let state = runtime.state().expect("state");
        assert_eq!(state.holder_of(offered), Some(trader));
        assert_eq!(state.holder_of(payment), Some(traveler));
        assert!(state.market_offers.is_empty());
        assert!(
            runtime
                .events()
                .iter()
                .any(|event| event.type_name() == EVENT_EXCHANGE_COMPLETED)
        );

        let action_id = runtime.next_action_id();
        let reject = runtime
            .submit(Action::AcceptOffer {
                action_id,
                offer_id,
                acceptor_id: trader,
                payment_batch_id: payment,
                deferred: false,
                initiated_by: None,
            })
            .expect("double accept");
        assert!(matches!(
            reject,
            ActionResult::Rejected { reason } if reason == "offer does not exist"
        ));
    }

    #[test]
    fn market_accept_rejects_cross_boundary() {
        let mut runtime = Runtime::bootstrap_playable("seed", "traveler").expect("boot");
        let traveler = EntityId::new(1);
        let trader = create_trader(&mut runtime);
        let offered = harvest_wood_for(&mut runtime, traveler);
        move_to(&mut runtime, traveler, BoundaryId::new(1));
        let payment = harvest_wood_for(&mut runtime, trader);
        // Leave acceptor in forest.
        assert_eq!(
            runtime
                .state()
                .expect("state")
                .entities
                .get(&trader)
                .expect("trader")
                .boundary_id,
            BoundaryId::new(2)
        );

        let offer_action = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::CreateBarterOffer {
                    action_id: offer_action,
                    offerer_id: traveler,
                    offered_batch_id: offered,
                    initiated_by: None,
                })
                .expect("offer")
                .is_accepted()
        );
        let offer_id = *runtime
            .state()
            .expect("state")
            .market_offers
            .keys()
            .next()
            .expect("offer");
        let accept_action = runtime.next_action_id();
        let rejected = runtime
            .submit(Action::AcceptOffer {
                action_id: accept_action,
                offer_id,
                acceptor_id: trader,
                payment_batch_id: payment,
                deferred: false,
                initiated_by: None,
            })
            .expect("accept");
        assert!(matches!(
            rejected,
            ActionResult::Rejected { reason } if reason == "accept requires market co-location"
        ));
        let _ = payment;
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn debt_repay_and_default_feed_reputation() {
        let mut runtime = Runtime::bootstrap_playable("seed", "traveler").expect("boot");
        runtime.ensure_builders_guild_policy().expect("guild");
        let traveler = EntityId::new(1);
        let trader = create_trader(&mut runtime);

        // Immediate repay path first with a fresh pair of batches.
        let offered = harvest_wood_for(&mut runtime, traveler);
        move_to(&mut runtime, traveler, BoundaryId::new(1));
        let payment = harvest_wood_for(&mut runtime, trader);
        move_to(&mut runtime, trader, BoundaryId::new(1));
        let action_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::CreateBarterOffer {
                    action_id,
                    offerer_id: traveler,
                    offered_batch_id: offered,
                    initiated_by: None,
                })
                .expect("offer")
                .is_accepted()
        );
        let offer_id = *runtime
            .state()
            .expect("state")
            .market_offers
            .keys()
            .next()
            .expect("offer");
        let action_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::AcceptOffer {
                    action_id,
                    offer_id,
                    acceptor_id: trader,
                    payment_batch_id: payment,
                    deferred: true,
                    initiated_by: None,
                })
                .expect("deferred accept")
                .is_accepted()
        );
        assert!(
            runtime
                .events()
                .iter()
                .any(|event| event.type_name() == EVENT_DEBT_CREATED)
        );
        assert_eq!(
            runtime.state().expect("state").holder_of(offered),
            Some(trader)
        );
        assert_eq!(
            runtime.state().expect("state").holder_of(payment),
            Some(trader)
        );
        let debt_id = *runtime
            .state()
            .expect("state")
            .debts
            .keys()
            .next()
            .expect("debt");
        let action_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::RepayDebt {
                    action_id,
                    debt_id,
                    payer_id: trader,
                    initiated_by: None,
                })
                .expect("repay")
                .is_accepted()
        );
        assert!(
            runtime
                .events()
                .iter()
                .any(|event| event.type_name() == EVENT_DEBT_REPAID)
        );
        assert_eq!(
            runtime.state().expect("state").holder_of(payment),
            Some(traveler)
        );
        assert!(runtime.state().expect("state").debts.is_empty());

        // Default path: new deferred debt, advance past due.
        let offered2 = harvest_wood_for(&mut runtime, traveler);
        move_to(&mut runtime, traveler, BoundaryId::new(1));
        let payment2 = harvest_wood_for(&mut runtime, trader);
        move_to(&mut runtime, trader, BoundaryId::new(1));
        let action_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::CreateBarterOffer {
                    action_id,
                    offerer_id: traveler,
                    offered_batch_id: offered2,
                    initiated_by: None,
                })
                .expect("offer2")
                .is_accepted()
        );
        let offer2 = *runtime
            .state()
            .expect("state")
            .market_offers
            .keys()
            .next()
            .expect("offer2");
        let action_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::AcceptOffer {
                    action_id,
                    offer_id: offer2,
                    acceptor_id: trader,
                    payment_batch_id: payment2,
                    deferred: true,
                    initiated_by: None,
                })
                .expect("deferred2")
                .is_accepted()
        );
        let now = runtime.state().expect("state").clock.time.get();
        let action_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::AdvanceTime {
                    action_id,
                    target: WorldTime::new(now + DEBT_DUE_DELAY),
                })
                .expect("default due")
                .is_accepted()
        );
        assert!(
            runtime
                .events()
                .iter()
                .any(|event| event.type_name() == EVENT_DEBT_DEFAULTED)
        );
        assert!(runtime.state().expect("state").debts.is_empty());
        let projection = runtime
            .project_reputation("builders_guild", trader)
            .expect("projection");
        assert_eq!(projection.stance, ReputationStance::Negative);
        assert!(!projection.evidence_event_ids.is_empty());
        assert!(
            runtime
                .events()
                .iter()
                .any(|event| event.type_name() == EVENT_OFFER_CREATED)
        );
        assert!(
            runtime
                .events()
                .iter()
                .any(|event| event.type_name() == EVENT_OFFER_ACCEPTED)
        );
        assert!(
            runtime
                .events()
                .iter()
                .any(|event| event.type_name() == EVENT_HOLDING_TRANSFERRED)
        );
    }

    #[test]
    fn deferred_accept_rejects_negative_builders_guild_stance() {
        let mut runtime = Runtime::bootstrap_playable("m14", "traveler").expect("boot");
        runtime.ensure_builders_guild_policy().expect("guild");
        let traveler = EntityId::new(1);
        let trader = create_trader(&mut runtime);

        // Create Negative stance via deferred debt default.
        let offered = harvest_wood_for(&mut runtime, traveler);
        move_to(&mut runtime, traveler, BoundaryId::new(1));
        let payment = harvest_wood_for(&mut runtime, trader);
        move_to(&mut runtime, trader, BoundaryId::new(1));
        let action_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::CreateBarterOffer {
                    action_id,
                    offerer_id: traveler,
                    offered_batch_id: offered,
                    initiated_by: None,
                })
                .expect("offer")
                .is_accepted()
        );
        let offer_id = *runtime
            .state()
            .expect("state")
            .market_offers
            .keys()
            .next()
            .expect("offer");
        let action_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::AcceptOffer {
                    action_id,
                    offer_id,
                    acceptor_id: trader,
                    payment_batch_id: payment,
                    deferred: true,
                    initiated_by: None,
                })
                .expect("deferred")
                .is_accepted()
        );
        let now = runtime.state().expect("state").clock.time.get();
        let action_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::AdvanceTime {
                    action_id,
                    target: WorldTime::new(now + DEBT_DUE_DELAY),
                })
                .expect("default")
                .is_accepted()
        );
        assert_eq!(
            runtime
                .project_reputation("builders_guild", trader)
                .expect("projection")
                .stance,
            ReputationStance::Negative
        );

        // Fresh offer + payment; deferred Accept must reject under Negative stance.
        let offered2 = harvest_wood_for(&mut runtime, traveler);
        move_to(&mut runtime, traveler, BoundaryId::new(1));
        let payment2 = harvest_wood_for(&mut runtime, trader);
        move_to(&mut runtime, trader, BoundaryId::new(1));
        let action_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::CreateBarterOffer {
                    action_id,
                    offerer_id: traveler,
                    offered_batch_id: offered2,
                    initiated_by: None,
                })
                .expect("offer2")
                .is_accepted()
        );
        let offer2 = *runtime
            .state()
            .expect("state")
            .market_offers
            .keys()
            .next()
            .expect("offer2");
        let action_id = runtime.next_action_id();
        let rejected = runtime
            .submit(Action::AcceptOffer {
                action_id,
                offer_id: offer2,
                acceptor_id: trader,
                payment_batch_id: payment2,
                deferred: true,
                initiated_by: None,
            })
            .expect("deferred2");
        assert!(matches!(
            rejected,
            ActionResult::Rejected { reason }
                if reason == "builders_guild stance rejects deferred credit"
        ));
    }

    #[test]
    fn market_offer_and_debt_survive_restart() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("market.db");
        let offer_id;
        let debt_id;
        let offered;
        let payment;
        {
            let mut runtime =
                Runtime::open_or_bootstrap_sqlite(&path, "seed", "traveler").expect("boot");
            let traveler = EntityId::new(1);
            let trader = create_trader(&mut runtime);
            offered = harvest_wood_for(&mut runtime, traveler);
            move_to(&mut runtime, traveler, BoundaryId::new(1));
            payment = harvest_wood_for(&mut runtime, trader);
            move_to(&mut runtime, trader, BoundaryId::new(1));
            let offer_action = runtime.next_action_id();
            assert!(
                runtime
                    .submit(Action::CreateBarterOffer {
                        action_id: offer_action,
                        offerer_id: traveler,
                        offered_batch_id: offered,
                        initiated_by: None,
                    })
                    .expect("offer")
                    .is_accepted()
            );
            offer_id = *runtime
                .state()
                .expect("state")
                .market_offers
                .keys()
                .next()
                .expect("offer");
            let accept_action = runtime.next_action_id();
            assert!(
                runtime
                    .submit(Action::AcceptOffer {
                        action_id: accept_action,
                        offer_id,
                        acceptor_id: trader,
                        payment_batch_id: payment,
                        deferred: true,
                        initiated_by: None,
                    })
                    .expect("accept")
                    .is_accepted()
            );
            debt_id = *runtime
                .state()
                .expect("state")
                .debts
                .keys()
                .next()
                .expect("debt");
        }
        let runtime = Runtime::open_sqlite(&path).expect("reopen");
        let state = runtime.state().expect("state");
        let trader_id = state
            .entities
            .values()
            .find(|entity| entity.name == "trader")
            .expect("trader")
            .id;
        assert!(state.debts.contains_key(&debt_id));
        assert_eq!(state.holder_of(offered), Some(trader_id));
        assert_eq!(state.holder_of(payment), Some(trader_id));
        assert!(!state.market_offers.contains_key(&offer_id));
    }

    /// Horizon III Completion Gate: enter, control, learn, gather, build,
    /// reputation, exchange, leave, return, and observe absences consequences.
    #[test]
    #[allow(clippy::too_many_lines)]
    fn horizon_iii_completion_gate_survives_absence() {
        use nexus_domain::KnowledgeSource;

        let dir = std::env::temp_dir().join(format!(
            "nexus-h3-gate-{}-{}",
            std::process::id(),
            WorldTime::new(42).get()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("dir");
        let path = dir.join("events.sqlite");

        let traveler = EntityId::new(1);
        let (trader, shelter_id, debt_id, offered, payment) = {
            let mut runtime =
                Runtime::open_or_bootstrap_sqlite(&path, "seed", "traveler").expect("boot");
            runtime.ensure_builders_guild_policy().expect("guild");

            // 1–2: Player enters and controls traveler.
            let action_id = runtime.next_action_id();
            assert!(
                runtime
                    .submit(Action::CreatePlayer {
                        action_id,
                        account_id: AccountId::new(1),
                        display_name: "gate-player".into(),
                    })
                    .expect("player")
                    .is_accepted()
            );
            let player = PlayerId::new(1);
            let action_id = runtime.next_action_id();
            assert!(
                runtime
                    .submit(Action::GrantEntityControl {
                        action_id,
                        player_id: player,
                        entity_id: traveler,
                    })
                    .expect("grant")
                    .is_accepted()
            );
            assert!(
                runtime
                    .state()
                    .expect("state")
                    .player_controls(player, traveler)
            );

            // 3–5: learn, gather, build persistent Shelter (practice quality).
            let wood = harvest_and_learn(&mut runtime);
            assert!(
                runtime
                    .state()
                    .expect("state")
                    .knows_recipe(traveler, RECIPE_SHELTER_V1)
            );
            move_to(&mut runtime, traveler, BoundaryId::new(1));
            let action_id = runtime.next_action_id();
            assert!(
                runtime
                    .submit(Action::StartBuildShelter {
                        action_id,
                        builder_id: traveler,
                        wood_batch_id: wood,
                        initiated_by: Some(player),
                    })
                    .expect("build")
                    .is_accepted()
            );
            let now = runtime.state().expect("state").clock.time.get();
            let action_id = runtime.next_action_id();
            assert!(
                runtime
                    .submit(Action::AdvanceTime {
                        action_id,
                        target: WorldTime::new(now + SHELTER_BUILD_DELAY),
                    })
                    .expect("complete shelter")
                    .is_accepted()
            );
            let shelter_id = runtime
                .state()
                .expect("state")
                .entities
                .values()
                .find(|entity| entity.kind == EntityKind::Shelter)
                .expect("shelter")
                .id;
            assert_eq!(
                runtime
                    .state()
                    .expect("state")
                    .practice_count(traveler, RECIPE_SHELTER_V1),
                1
            );

            // Teach / observe (M10): second Entity gets Knowledge without practice.
            let trader = create_trader(&mut runtime);
            move_to(&mut runtime, trader, BoundaryId::new(1));
            let action_id = runtime.next_action_id();
            assert!(
                runtime
                    .submit(Action::TeachShelterRecipe {
                        action_id,
                        teacher_id: traveler,
                        learner_id: trader,
                        initiated_by: Some(player),
                    })
                    .expect("teach")
                    .is_accepted()
            );
            assert_eq!(
                runtime
                    .state()
                    .expect("state")
                    .knowledge_source
                    .get(&(trader, RECIPE_SHELTER_V1.to_owned())),
                Some(&KnowledgeSource::Taught {
                    teacher_id: traveler
                })
            );
            assert_eq!(
                runtime
                    .state()
                    .expect("state")
                    .practice_count(trader, RECIPE_SHELTER_V1),
                0
            );

            // 6: contextual guild reputation from craft Events.
            let reputation = runtime
                .project_reputation("builders_guild", traveler)
                .expect("reputation");
            assert_eq!(reputation.stance, ReputationStance::Positive);
            assert!(!reputation.evidence_event_ids.is_empty());

            // 7: exchange value via deferred Market Offer → Debt.
            let offered = harvest_wood_for(&mut runtime, traveler);
            move_to(&mut runtime, traveler, BoundaryId::new(1));
            let payment = harvest_wood_for(&mut runtime, trader);
            move_to(&mut runtime, trader, BoundaryId::new(1));
            let action_id = runtime.next_action_id();
            assert!(
                runtime
                    .submit(Action::CreateBarterOffer {
                        action_id,
                        offerer_id: traveler,
                        offered_batch_id: offered,
                        initiated_by: Some(player),
                    })
                    .expect("offer")
                    .is_accepted()
            );
            let offer_id = *runtime
                .state()
                .expect("state")
                .market_offers
                .keys()
                .next()
                .expect("offer");
            let action_id = runtime.next_action_id();
            assert!(
                runtime
                    .submit(Action::AcceptOffer {
                        action_id,
                        offer_id,
                        acceptor_id: trader,
                        payment_batch_id: payment,
                        deferred: true,
                        initiated_by: None,
                    })
                    .expect("accept deferred")
                    .is_accepted()
            );
            let debt_id = *runtime
                .state()
                .expect("state")
                .debts
                .keys()
                .next()
                .expect("debt");

            // 8: leave (drop runtime; journal remains).
            (trader, shelter_id, debt_id, offered, payment)
        };

        // 9–10: return; consequences persist; advance time → default in absence.
        {
            let mut runtime = Runtime::open_sqlite(&path).expect("return");
            let state = runtime.state().expect("state");
            assert!(state.contains_entity(shelter_id));
            assert!(state.contains_entity(traveler));
            assert!(state.debts.contains_key(&debt_id));
            assert_eq!(state.holder_of(offered), Some(trader));
            assert_eq!(state.holder_of(payment), Some(trader));
            assert_eq!(
                runtime
                    .project_reputation("builders_guild", traveler)
                    .expect("reputation")
                    .stance,
                ReputationStance::Positive
            );

            let now = state.clock.time.get();
            let action_id = runtime.next_action_id();
            assert!(
                runtime
                    .submit(Action::AdvanceTime {
                        action_id,
                        target: WorldTime::new(now + DEBT_DUE_DELAY),
                    })
                    .expect("absence tick")
                    .is_accepted()
            );
            assert!(
                runtime
                    .events()
                    .iter()
                    .any(|event| event.type_name() == EVENT_DEBT_DEFAULTED)
            );
            assert!(runtime.state().expect("state").debts.is_empty());
            assert_eq!(
                runtime
                    .project_reputation("builders_guild", trader)
                    .expect("defaulter")
                    .stance,
                ReputationStance::Negative
            );
            assert!(runtime.state().expect("state").contains_entity(shelter_id));
        }

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn linked_crates_remain_stable() {
        assert_eq!(
            linked_crates(),
            [
                "nexus-core",
                "nexus-events",
                "nexus-domain",
                "nexus-runtime"
            ]
        );
    }
}

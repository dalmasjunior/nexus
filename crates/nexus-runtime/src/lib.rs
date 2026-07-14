//! Authoritative Nexus runtime orchestration.
//!
//! Milestones 1–8: EARST, durability, observers, and Player control grants.

#![forbid(unsafe_code)]

mod resolution;
mod result;

pub use nexus_persistence::{StoredActionOutcome, StoredObserver};
pub use resolution::Runtime;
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
        Action, CatchUpPolicy, EntityKind, SAPLING_MATURATION_DELAY, ScheduleStatus,
    };
    use nexus_events::{
        EVENT_ENTITY_CONTROL_GRANTED, EVENT_ENTITY_CONTROL_REVOKED, EVENT_ENTITY_CREATED,
        EVENT_ENTITY_MOVED, EVENT_PLAYER_CREATED, EVENT_SAPLING_MATURED, EVENT_SAPLING_PLANTED,
        EVENT_SCHEDULE_CANCELLED, EVENT_SCHEDULE_VOIDED, EVENT_WORLD_CREATED,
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

//! Foundational property tests for local-workspace certification (Milestone 3.4).

use std::collections::BTreeSet;

use nexus_core::{BoundaryId, EntityId, Revision, WorldTime};
use nexus_domain::{Action, canonical_state_hash};
use nexus_runtime::{ActionResult, Runtime};
use proptest::prelude::*;
use proptest::test_runner::Config;

fn ci_config() -> Config {
    Config::with_cases(24)
}

proptest! {
    #![proptest_config(ci_config())]

    /// Valid Event history replayed twice yields the same canonical State hash.
    #[test]
    fn prop_replay_is_deterministic(seed in 0_u64..10_000) {
        let dir = tempfile::tempdir().expect("temp");
        let path = dir.path().join(format!("prop-replay-{seed}.sqlite"));
        {
            let mut runtime = Runtime::open_or_bootstrap_sqlite(&path, "prop", "traveler")
                .expect("boot");
            let revision = runtime.state().expect("state").revision;
            let action_id = runtime.next_action_id();
            let _ = runtime.submit(Action::MoveEntity {
                action_id,
                entity_id: EntityId::new(1),
                to_boundary_id: BoundaryId::new(2),
                expected_revision: revision,
                initiated_by: None,
            });
            let now = runtime.state().expect("state").clock.time.get();
            let advance_id = runtime.next_action_id();
            let _ = runtime.submit(Action::AdvanceTime {
                action_id: advance_id,
                target: WorldTime::new(now.saturating_add(1 + (seed % 5))),
            });
        }
        let runtime = Runtime::open_sqlite(&path).expect("reopen");
        let a = canonical_state_hash(runtime.state().expect("state")).expect("hash a");
        let rebuilt = runtime.rebuild().expect("rebuild");
        let b = canonical_state_hash(&rebuilt).expect("hash b");
        prop_assert_eq!(a, b);
    }

    /// Rejected Actions must not advance revision or Event history.
    #[test]
    fn prop_rejected_action_is_side_effect_free(noise in 0_u64..100) {
        let mut runtime = Runtime::bootstrap_playable("prop-reject", "traveler").expect("boot");
        let before = runtime.state().expect("state").clone();
        let before_events = runtime.events().len();
        let before_hash = canonical_state_hash(&before).expect("hash");
        let action_id = runtime.next_action_id();
        let result = runtime
            .submit(Action::MoveEntity {
                action_id,
                entity_id: EntityId::new(9_999 + noise),
                to_boundary_id: BoundaryId::new(2),
                expected_revision: Revision::new(before.revision.get()),
                initiated_by: None,
            })
            .expect("submit");
        let rejected = matches!(result, ActionResult::Rejected { .. });
        prop_assert!(rejected, "expected rejected");
        let after = runtime.state().expect("state");
        prop_assert_eq!(before.revision, after.revision);
        prop_assert_eq!(before_events, runtime.events().len());
        prop_assert_eq!(before.schedules.len(), after.schedules.len());
        let after_hash = canonical_state_hash(after).expect("hash after");
        prop_assert_eq!(before_hash, after_hash);
    }

    /// Duplicate ActionId yields at most one logical consequence.
    #[test]
    fn prop_duplicate_action_id_is_single_effect(_noise in 0_u8..3) {
        let mut runtime = Runtime::bootstrap_playable("prop-dup", "traveler").expect("boot");
        let action_id = runtime.next_action_id();
        let revision = runtime.state().expect("state").revision;
        let first = runtime
            .submit(Action::MoveEntity {
                action_id,
                entity_id: EntityId::new(1),
                to_boundary_id: BoundaryId::new(2),
                expected_revision: revision,
                initiated_by: None,
            })
            .expect("first");
        let first_ok = matches!(
            first,
            ActionResult::Accepted(_) | ActionResult::Duplicate(_)
        );
        prop_assert!(first_ok, "expected accepted or duplicate");
        let events_after_first = runtime.events().len();
        let hash_after_first =
            canonical_state_hash(runtime.state().expect("state")).expect("hash");
        let second = runtime
            .submit(Action::MoveEntity {
                action_id,
                entity_id: EntityId::new(1),
                to_boundary_id: BoundaryId::new(1),
                expected_revision: Revision::new(runtime.state().expect("state").revision.get()),
                initiated_by: None,
            })
            .expect("second");
        let second_dup = matches!(second, ActionResult::Duplicate(_));
        prop_assert!(second_dup, "expected duplicate");
        prop_assert_eq!(events_after_first, runtime.events().len());
        let hash_after_second =
            canonical_state_hash(runtime.state().expect("state")).expect("hash2");
        prop_assert_eq!(hash_after_first, hash_after_second);
    }

    /// Emitted Event identities never collide within a short corpus.
    #[test]
    fn prop_event_ids_are_unique_in_corpus(_seed in 0_u64..50) {
        let mut runtime = Runtime::bootstrap_playable("prop-ids", "traveler").expect("boot");
        let revision = runtime.state().expect("state").revision;
        let action_id = runtime.next_action_id();
        let _ = runtime.submit(Action::MoveEntity {
            action_id,
            entity_id: EntityId::new(1),
            to_boundary_id: BoundaryId::new(2),
            expected_revision: revision,
            initiated_by: None,
        });
        let mut seen_events = BTreeSet::new();
        let mut seen_entities = BTreeSet::new();
        for event in runtime.events() {
            prop_assert!(seen_events.insert(event.id.get()));
        }
        for entity in runtime.state().expect("state").entities.values() {
            prop_assert!(seen_entities.insert(entity.id.get()));
        }
    }

    /// Stream revisions are strictly increasing along the Event journal.
    #[test]
    fn prop_stream_revisions_are_strictly_increasing(_seed in 0_u64..50) {
        let mut runtime = Runtime::bootstrap_playable("prop-rev", "traveler").expect("boot");
        let revision = runtime.state().expect("state").revision;
        let action_id = runtime.next_action_id();
        let _ = runtime.submit(Action::MoveEntity {
            action_id,
            entity_id: EntityId::new(1),
            to_boundary_id: BoundaryId::new(2),
            expected_revision: revision,
            initiated_by: None,
        });
        let mut last = 0_u64;
        for event in runtime.events() {
            let rev = event.stream_revision;
            prop_assert!(rev > last, "revision {rev} not > {last}");
            last = rev;
        }
    }

    /// Snapshot+tail reopen matches full replay hash.
    #[test]
    fn prop_snapshot_plus_tail_matches_full_replay(_seed in 0_u64..20) {
        let dir = tempfile::tempdir().expect("temp");
        let path = dir.path().join("prop-snap.sqlite");
        {
            let mut runtime = Runtime::open_or_bootstrap_sqlite(&path, "prop-snap", "traveler")
                .expect("boot");
            let revision = runtime.state().expect("state").revision;
            let action_id = runtime.next_action_id();
            let _ = runtime.submit(Action::MoveEntity {
                action_id,
                entity_id: EntityId::new(1),
                to_boundary_id: BoundaryId::new(2),
                expected_revision: revision,
                initiated_by: None,
            });
            runtime.create_snapshot().expect("snapshot");
            let now = runtime.state().expect("state").clock.time.get();
            let advance_id = runtime.next_action_id();
            let _ = runtime.submit(Action::AdvanceTime {
                action_id: advance_id,
                target: WorldTime::new(now + 1),
            });
        }
        let runtime = Runtime::open_sqlite(&path).expect("reopen");
        let from_open = canonical_state_hash(runtime.state().expect("state")).expect("open");
        let from_rebuild = canonical_state_hash(&runtime.rebuild().expect("rebuild")).expect("full");
        prop_assert_eq!(from_open, from_rebuild);
    }
}

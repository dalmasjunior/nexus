//! Durable Event journal adapters for Nexus.
//!
//! Milestones 4–5 use SQLite for local development and deterministic tests.
//! Events and Snapshots share a database file, but Snapshots are never Events.
//! The conceptual architecture depends on [`nexus_events::EventJournal`], not
//! on a particular database product.

#![forbid(unsafe_code)]

mod sqlite;

pub use sqlite::{SqliteEventJournal, StoredActionOutcome, StoredObserver};

/// Crate identity used by dependents to verify workspace linkage.
pub const CRATE_NAME: &str = "nexus-persistence";

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_core::{ActionId, BoundaryId, EventId, StreamId, WorldId, WorldTime};
    use nexus_events::{
        AppendBatch, DomainEvent, EVENT_SCHEMA_VERSION, EventJournal, EventRecord,
        PersistedActionOutcome,
    };
    use tempfile::TempDir;

    fn sample_event(revision: u64, event_id: u64) -> EventRecord {
        EventRecord::new(
            EventId::new(event_id),
            ActionId::new(event_id),
            WorldId::new(1),
            StreamId::new(1),
            revision,
            0,
            WorldTime::new(revision),
            1_700_000_000_000,
            DomainEvent::WorldCreated {
                world_id: WorldId::new(1),
                name: "seed".into(),
                village_id: BoundaryId::new(1),
                forest_id: BoundaryId::new(2),
            },
        )
    }

    #[test]
    fn append_success_and_read_stream() {
        let dir = TempDir::new().expect("temp");
        let path = dir.path().join("events.sqlite");
        let mut journal = SqliteEventJournal::open(&path).expect("open");
        let committed = journal
            .append_batch(AppendBatch {
                events: vec![sample_event(1, 1)],
                action_outcomes: vec![PersistedActionOutcome::Accepted {
                    action_id: ActionId::new(1),
                    event_ids: vec![EventId::new(1)],
                }],
                expected_stream_revision: Some(0),
                client_action: None,
            })
            .expect("append");
        assert_eq!(committed[0].commit_position, 1);
        assert_eq!(committed[0].schema_version, EVENT_SCHEMA_VERSION);
        assert_eq!(journal.stream_revision(StreamId::new(1)).expect("rev"), 1);
        assert_eq!(
            journal.read_stream(StreamId::new(1)).expect("read").len(),
            1
        );
        assert_eq!(CRATE_NAME, "nexus-persistence");
    }

    #[test]
    fn duplicate_event_id_is_rejected() {
        let dir = TempDir::new().expect("temp");
        let mut journal = SqliteEventJournal::open(dir.path().join("events.sqlite")).expect("open");
        journal
            .append_batch(AppendBatch {
                events: vec![sample_event(1, 1)],
                action_outcomes: vec![],
                expected_stream_revision: Some(0),
                client_action: None,
            })
            .expect("first");
        let err = journal
            .append_batch(AppendBatch {
                events: vec![sample_event(2, 1)],
                action_outcomes: vec![],
                expected_stream_revision: Some(1),
                client_action: None,
            })
            .expect_err("duplicate event id");
        assert!(err.to_string().contains("duplicate event id"));
    }

    #[test]
    fn stale_revision_is_rejected() {
        let dir = TempDir::new().expect("temp");
        let mut journal = SqliteEventJournal::open(dir.path().join("events.sqlite")).expect("open");
        journal
            .append_batch(AppendBatch {
                events: vec![sample_event(1, 1)],
                action_outcomes: vec![],
                expected_stream_revision: Some(0),
                client_action: None,
            })
            .expect("first");
        let err = journal
            .append_batch(AppendBatch {
                events: vec![sample_event(2, 2)],
                action_outcomes: vec![],
                expected_stream_revision: Some(0),
                client_action: None,
            })
            .expect_err("stale");
        assert!(matches!(err, nexus_core::NexusError::Conflict(_)));
    }

    #[test]
    fn atomic_batch_failure_rolls_back() {
        let dir = TempDir::new().expect("temp");
        let mut journal = SqliteEventJournal::open(dir.path().join("events.sqlite")).expect("open");
        let mut second = sample_event(2, 2);
        second.stream_revision = 99; // invalid relative to expected next
        let err = journal
            .append_batch(AppendBatch {
                events: vec![sample_event(1, 1), second],
                action_outcomes: vec![],
                expected_stream_revision: Some(0),
                client_action: None,
            })
            .expect_err("batch");
        assert!(err.to_string().contains("stream revision"));
        assert_eq!(journal.stream_revision(StreamId::new(1)).expect("rev"), 0);
        assert!(
            journal
                .read_stream(StreamId::new(1))
                .expect("read")
                .is_empty()
        );
    }

    #[test]
    fn action_outcome_survives_reopen() {
        let dir = TempDir::new().expect("temp");
        let path = dir.path().join("events.sqlite");
        {
            let mut journal = SqliteEventJournal::open(&path).expect("open");
            journal
                .append_batch(AppendBatch {
                    events: vec![sample_event(1, 1)],
                    action_outcomes: vec![PersistedActionOutcome::Accepted {
                        action_id: ActionId::new(7),
                        event_ids: vec![EventId::new(1)],
                    }],
                    expected_stream_revision: Some(0),
                    client_action: None,
                })
                .expect("append");
        }
        let journal = SqliteEventJournal::open(&path).expect("reopen");
        let outcome = journal
            .resolve_action_outcome(ActionId::new(7))
            .expect("resolve")
            .expect("present");
        assert_eq!(
            outcome,
            PersistedActionOutcome::Accepted {
                action_id: ActionId::new(7),
                event_ids: vec![EventId::new(1)],
            }
        );
        assert_eq!(
            journal
                .read_world_history(WorldId::new(1))
                .expect("history")
                .len(),
            1
        );
    }
}

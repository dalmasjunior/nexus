//! Durable Event journal contract (storage-agnostic).

use nexus_core::{ActionId, EventId, NexusResult, StreamId, WorldId};

use crate::types::EventRecord;

/// Persisted Action outcome used for restart-safe idempotency.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PersistedActionOutcome {
    /// Action was accepted and produced Events.
    Accepted {
        /// Action identity.
        action_id: ActionId,
        /// Committed Event identities.
        event_ids: Vec<EventId>,
    },
    /// Action was rejected without World facts.
    Rejected {
        /// Action identity.
        action_id: ActionId,
        /// Stable rejection reason.
        reason: String,
    },
}

impl PersistedActionOutcome {
    /// Returns the Action identity.
    #[must_use]
    pub const fn action_id(&self) -> ActionId {
        match self {
            Self::Accepted { action_id, .. } | Self::Rejected { action_id, .. } => *action_id,
        }
    }
}

/// Atomic append request for one or more Events plus Action outcomes.
#[derive(Clone, Debug)]
pub struct AppendBatch {
    /// Events to append in order.
    pub events: Vec<EventRecord>,
    /// Action outcomes recorded with the same commit.
    pub action_outcomes: Vec<PersistedActionOutcome>,
    /// When set, the stream revision before append must equal this value.
    pub expected_stream_revision: Option<u64>,
    /// Optional Client Action binding persisted in the same transaction.
    pub client_action: Option<ClientActionBinding>,
}

/// Client-facing idempotency binding (ADR public-alpha M1.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClientActionBinding {
    /// Authoritative Player subject.
    pub player_id: u64,
    /// Client-chosen Action identity.
    pub client_action_id: u64,
    /// Observer that submitted (for resolve queries).
    pub observer_id: u64,
    /// Canonical hash of the Client Action payload.
    pub payload_hash: [u8; 32],
    /// Host-internal Action identity allocated for this submission.
    pub internal_action_id: u64,
    /// Serialized outcome JSON (`StoredActionOutcome` shape).
    pub outcome_json: String,
}

/// Storage-agnostic durable Event journal.
pub trait EventJournal: Send {
    /// Appends an Event batch atomically.
    fn append_batch(&mut self, batch: AppendBatch) -> NexusResult<Vec<EventRecord>>;

    /// Reads one stream in append order.
    fn read_stream(&self, stream_id: StreamId) -> NexusResult<Vec<EventRecord>>;

    /// Reads Events in one stream after the given commit position.
    fn read_stream_after(
        &self,
        stream_id: StreamId,
        after_commit_position: u64,
    ) -> NexusResult<Vec<EventRecord>>;

    /// Reads all Events for a World in commit order.
    fn read_world_history(&self, world_id: WorldId) -> NexusResult<Vec<EventRecord>>;

    /// Resolves a previously recorded Action outcome, if any.
    fn resolve_action_outcome(
        &self,
        action_id: ActionId,
    ) -> NexusResult<Option<PersistedActionOutcome>>;

    /// Returns the current stream revision (0 when empty).
    fn stream_revision(&self, stream_id: StreamId) -> NexusResult<u64>;

    /// Checks that the stream is at the expected revision.
    fn check_expected_revision(
        &self,
        stream_id: StreamId,
        expected_revision: u64,
    ) -> NexusResult<()> {
        let current = self.stream_revision(stream_id)?;
        if current != expected_revision {
            return Err(nexus_core::NexusError::Conflict("stale stream revision"));
        }
        Ok(())
    }
}

//! In-memory append-only Event store for hot-path materialization.

use crate::types::EventRecord;
use nexus_core::{NexusError, NexusResult, StreamId};

/// Append-only store of authoritative Events for one stream.
#[derive(Clone, Debug)]
pub struct EventStore {
    stream_id: StreamId,
    events: Vec<EventRecord>,
}

impl EventStore {
    /// Creates an empty store for a stream.
    #[must_use]
    pub const fn new(stream_id: StreamId) -> Self {
        Self {
            stream_id,
            events: Vec::new(),
        }
    }

    /// Rebuilds an in-memory store from durable history.
    #[must_use]
    pub fn from_events(stream_id: StreamId, events: Vec<EventRecord>) -> Self {
        Self { stream_id, events }
    }

    /// Returns the stream identity.
    #[must_use]
    pub const fn stream_id(&self) -> StreamId {
        self.stream_id
    }

    /// Returns the number of stored Events.
    #[must_use]
    pub fn len(&self) -> usize {
        self.events.len()
    }

    /// Returns true when no Events are stored.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    /// Returns the current stream revision (last committed position).
    #[must_use]
    pub fn revision(&self) -> u64 {
        u64::try_from(self.events.len()).expect("event count fits u64")
    }

    /// Returns the next stream revision for an append.
    #[must_use]
    pub fn next_revision(&self) -> u64 {
        self.revision() + 1
    }

    /// Appends an Event. Stream identity and revision must be consistent.
    pub fn append(&mut self, record: EventRecord) -> NexusResult<()> {
        if record.stream_id != self.stream_id {
            return Err(NexusError::Invariant("event stream mismatch"));
        }
        let expected = self.next_revision();
        if record.stream_revision != expected {
            return Err(NexusError::Invariant("event stream revision mismatch"));
        }
        if let Some(last) = self.events.last() {
            if record.id.get() <= last.id.get() {
                return Err(NexusError::Invariant("event ids must increase"));
            }
            if record.commit_position <= last.commit_position {
                return Err(NexusError::Invariant("commit positions must increase"));
            }
        }
        self.events.push(record);
        Ok(())
    }

    /// Appends a previously validated batch.
    pub fn append_all(&mut self, records: Vec<EventRecord>) -> NexusResult<()> {
        for record in records {
            self.append(record)?;
        }
        Ok(())
    }

    /// Returns all Events in append order.
    #[must_use]
    pub fn events(&self) -> &[EventRecord] {
        &self.events
    }
}

//! Event model for Nexus.
//!
//! Events are immutable facts produced by accepted Resolution and consumed by
//! Reducers to materialize State.

#![forbid(unsafe_code)]

mod store;
mod types;

pub use store::EventStore;
pub use types::{
    DomainEvent, EVENT_ENTITY_CREATED, EVENT_ENTITY_MOVED, EVENT_SAPLING_CUT,
    EVENT_SAPLING_MATURED, EVENT_SAPLING_PLANTED, EVENT_SCHEDULE_VOIDED, EVENT_WORLD_CREATED,
    EVENT_WORLD_TIME_ADVANCED, EventRecord,
};

/// Crate identity used by dependents to verify workspace linkage.
pub const CRATE_NAME: &str = "nexus-events";

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_core::{ActionId, BoundaryId, EventId, StreamId, WorldId, WorldTime};

    #[test]
    fn store_appends_and_iterates_in_order() {
        let mut store = EventStore::new(StreamId::new(1));
        let record = EventRecord::new(
            EventId::new(1),
            ActionId::new(1),
            WorldId::new(1),
            StreamId::new(1),
            1,
            WorldTime::new(1),
            DomainEvent::WorldCreated {
                world_id: WorldId::new(1),
                name: "seed".into(),
                village_id: BoundaryId::new(1),
                forest_id: BoundaryId::new(2),
            },
        );
        store.append(record).expect("append");
        assert_eq!(store.len(), 1);
        assert_eq!(store.events()[0].type_name(), EVENT_WORLD_CREATED);
        assert_eq!(CRATE_NAME, "nexus-events");
    }
}

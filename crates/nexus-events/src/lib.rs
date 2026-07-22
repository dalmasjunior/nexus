//! Event model for Nexus.
//!
//! Events are immutable facts produced by accepted Resolution and consumed by
//! Reducers to materialize State.

#![forbid(unsafe_code)]

mod journal;
mod store;
mod types;

pub use journal::{AppendBatch, ClientActionBinding, EventJournal, PersistedActionOutcome};
pub use store::EventStore;
pub use types::{
    DomainEvent, EVENT_ATTACK_RESOLVED, EVENT_CRAFTING_PROCESS_CANCELLED,
    EVENT_CRAFTING_PROCESS_COMPLETED, EVENT_CRAFTING_PROCESS_STARTED, EVENT_CREATURE_DESPAWNED,
    EVENT_CREATURE_DIED, EVENT_CREATURE_RESPAWN_SCHEDULED, EVENT_CREATURE_SPAWNED,
    EVENT_DAMAGE_APPLIED, EVENT_DEBT_CREATED, EVENT_DEBT_DEFAULTED, EVENT_DEBT_REPAID,
    EVENT_ENTITY_CONTROL_GRANTED, EVENT_ENTITY_CONTROL_REVOKED, EVENT_ENTITY_CONTROL_TRANSFERRED,
    EVENT_ENTITY_CREATED, EVENT_ENTITY_MOVED, EVENT_EXCHANGE_COMPLETED,
    EVENT_FOREST_REGROWTH_SCHEDULED, EVENT_HARVEST_PROCESS_CANCELLED,
    EVENT_HARVEST_PROCESS_STARTED, EVENT_HOLDING_TRANSFERRED, EVENT_LOOT_GENERATED,
    EVENT_OFFER_ACCEPTED, EVENT_OFFER_CANCELLED, EVENT_OFFER_CREATED, EVENT_PERSONA_CREATED,
    EVENT_PLAYER_CREATED, EVENT_PRIVATE_REPUTATION_NOTE_RECORDED, EVENT_RECIPE_KNOWLEDGE_ACQUIRED,
    EVENT_REPUTATION_POLICY_REGISTERED, EVENT_REPUTATION_POLICY_VERSION_PUBLISHED,
    EVENT_RULE_VERSION, EVENT_SAPLING_CUT, EVENT_SAPLING_MATURED, EVENT_SAPLING_PLANTED,
    EVENT_SCHEDULE_CANCELLED, EVENT_SCHEDULE_VOIDED, EVENT_SCHEMA_VERSION, EVENT_TREE_HARVESTED,
    EVENT_WORLD_CREATED, EVENT_WORLD_TIME_ADVANCED, EventRecord,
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
            1,
            WorldTime::new(1),
            0,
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

    #[test]
    fn event_schema_round_trip() {
        let record = EventRecord::new(
            EventId::new(2),
            ActionId::new(2),
            WorldId::new(1),
            StreamId::new(1),
            2,
            2,
            WorldTime::new(2),
            123,
            DomainEvent::ScheduleVoided {
                world_id: WorldId::new(1),
                schedule_id: nexus_core::ScheduleId::new(1),
                reason: "sapling no longer present".into(),
            },
        );
        let json = serde_json::to_string(&record).expect("serialize");
        let decoded: EventRecord = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(decoded, record);
        assert_eq!(decoded.schema_version, EVENT_SCHEMA_VERSION);
        assert_eq!(decoded.rule_version, EVENT_RULE_VERSION);
    }
}

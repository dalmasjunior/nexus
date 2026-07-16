//! Domain concepts for Nexus.
//!
//! Domain rules belong here. Transport, persistence engines, and UI do not.

#![forbid(unsafe_code)]

mod action;
mod creature;
mod entity;
mod knowledge;
mod market;
mod observer;
mod player;
mod reduce;
mod reputation;
mod schedule;
mod serde_maps;
mod snapshot;
mod state;
mod world;

pub use action::{
    Action, CREATURE_FOREST_WOLF, DEBT_DUE_DELAY, FOREST_REGROWTH_DELAY, FOREST_TREE_TARGET,
    HARVEST_DELAY, RECIPE_SHELTER_V1, REQUESTED_KIND_WOOD, SAPLING_MATURATION_DELAY,
    SHELTER_BUILD_DELAY, TRAVELER_MAX_HEALTH, WOLF_ATTACK_COOLDOWN, WOLF_ATTACK_DAMAGE,
    WOLF_MAX_ALIVE, WOLF_MAX_HEALTH, WOLF_RESPAWN_DELAY,
};
pub use creature::CreatureRecord;
pub use entity::{EntityKind, EntityLifecycle, EntityRecord};
pub use knowledge::{KnowledgeSource, shelter_quality_from_practice};
pub use market::{DebtRecord, MarketOfferRecord};
pub use observer::Lens;
pub use player::{ControlGrant, PersonaRecord, PlayerRecord};
pub use reduce::{apply_event, rebuild_from_snapshot, rebuild_world};
pub use reputation::{
    PrivateReputationNote, ReputationPolicy, ReputationProjection, ReputationStance,
};
pub use schedule::{CatchUpPolicy, DurableSchedule, ScheduleKind, ScheduleRecord, ScheduleStatus};
pub use snapshot::{
    SNAPSHOT_RULE_VERSION, SNAPSHOT_SCHEMA_VERSION, SnapshotRecord, SnapshotScope,
    canonical_state_hash,
};
pub use state::WorldState;
pub use world::{BoundaryConnection, BoundaryRecord, WorldClock, WorldMetadata};

/// Crate identity used by dependents to verify workspace linkage.
pub const CRATE_NAME: &str = "nexus-domain";

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_core::{
        ActionId, BoundaryId, EntityId, EventId, ScheduleId, StreamId, WorldId, WorldTime,
    };
    use nexus_events::{DomainEvent, EventRecord};

    #[test]
    fn schedule_matures_through_history() {
        let events = [
            EventRecord::new(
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
            ),
            EventRecord::new(
                EventId::new(2),
                ActionId::new(2),
                WorldId::new(1),
                StreamId::new(1),
                2,
                2,
                WorldTime::new(2),
                0,
                DomainEvent::SaplingPlanted {
                    world_id: WorldId::new(1),
                    entity_id: EntityId::new(1),
                    name: "oak".into(),
                    boundary_id: BoundaryId::new(2),
                    schedule_id: ScheduleId::new(1),
                    matures_at: WorldTime::new(5),
                    completes_schedule_id: None,
                },
            ),
            EventRecord::new(
                EventId::new(3),
                ActionId::new(3),
                WorldId::new(1),
                StreamId::new(1),
                3,
                3,
                WorldTime::new(5),
                0,
                DomainEvent::WorldTimeAdvanced {
                    world_id: WorldId::new(1),
                    to: WorldTime::new(5),
                },
            ),
            EventRecord::new(
                EventId::new(4),
                ActionId::new(4),
                WorldId::new(1),
                StreamId::new(1),
                4,
                4,
                WorldTime::new(5),
                0,
                DomainEvent::SaplingMatured {
                    world_id: WorldId::new(1),
                    entity_id: EntityId::new(1),
                    schedule_id: ScheduleId::new(1),
                },
            ),
        ];

        let state = rebuild_world(&events).expect("rebuild");
        assert_eq!(state.entities[&EntityId::new(1)].kind, EntityKind::Tree);
        assert!(state.schedules.is_empty());
        assert_eq!(state.clock.time, WorldTime::new(5));
        assert_eq!(CRATE_NAME, "nexus-domain");
    }
}

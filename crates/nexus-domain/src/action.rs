//! Domain Actions for Milestones 1–6.

use nexus_core::{ActionId, BoundaryId, EntityId, Revision, ScheduleId, WorldTime};

/// Maturation delay in World Time units after planting a sapling.
pub const SAPLING_MATURATION_DELAY: u64 = 3;

/// Requested changes submitted to Resolution.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Create the playable World with village ↔ forest topology.
    CreateWorld {
        /// Client-supplied Action identity used for idempotency.
        action_id: ActionId,
        /// World name.
        name: String,
    },
    /// Create an Entity inside the village.
    CreateEntity {
        /// Client-supplied Action identity used for idempotency.
        action_id: ActionId,
        /// Entity name.
        name: String,
    },
    /// Move an Entity to a connected Boundary.
    MoveEntity {
        /// Client-supplied Action identity used for idempotency.
        action_id: ActionId,
        /// Entity that should move.
        entity_id: EntityId,
        /// Destination Boundary.
        to_boundary_id: BoundaryId,
        /// Expected State revision for optimistic concurrency.
        expected_revision: Revision,
    },
    /// Plant a sapling in the forest and schedule maturation reevaluation.
    PlantSapling {
        /// Action identity.
        action_id: ActionId,
        /// Sapling display name.
        name: String,
    },
    /// Cut/remove a sapling before maturation.
    CutSapling {
        /// Action identity.
        action_id: ActionId,
        /// Sapling to remove.
        entity_id: EntityId,
    },
    /// Advance World Time and reevaluate due schedules.
    AdvanceTime {
        /// Action identity.
        action_id: ActionId,
        /// Target World Time (must be greater than current).
        target: WorldTime,
    },
    /// Cancel a pending schedule before due reevaluation.
    CancelSchedule {
        /// Action identity.
        action_id: ActionId,
        /// Schedule to cancel.
        schedule_id: ScheduleId,
    },
}

impl Action {
    /// Returns the Action identity.
    #[must_use]
    pub const fn action_id(&self) -> ActionId {
        match self {
            Self::CreateWorld { action_id, .. }
            | Self::CreateEntity { action_id, .. }
            | Self::MoveEntity { action_id, .. }
            | Self::PlantSapling { action_id, .. }
            | Self::CutSapling { action_id, .. }
            | Self::AdvanceTime { action_id, .. }
            | Self::CancelSchedule { action_id, .. } => *action_id,
        }
    }
}

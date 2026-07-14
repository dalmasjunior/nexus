//! Domain Actions for Milestones 1–8.

use nexus_core::{
    AccountId, ActionId, BoundaryId, EntityId, PlayerId, Revision, ScheduleId, WorldTime,
};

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
        /// External initiating Player when the move is Player-authorized.
        ///
        /// When present, Resolution requires an active control grant.
        /// When absent, the Action is treated as system/internal agency.
        initiated_by: Option<PlayerId>,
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
    /// Create an external Player associated with an Account boundary.
    CreatePlayer {
        /// Action identity.
        action_id: ActionId,
        /// Opaque Account identity (stub boundary; not credentials).
        account_id: AccountId,
        /// Diagnostic display name.
        display_name: String,
    },
    /// Create a Persona for a Player.
    CreatePersona {
        /// Action identity.
        action_id: ActionId,
        /// Owning Player.
        player_id: PlayerId,
        /// Presentation name.
        name: String,
    },
    /// Grant a Player control of an Entity.
    GrantEntityControl {
        /// Action identity.
        action_id: ActionId,
        /// Player receiving control.
        player_id: PlayerId,
        /// Entity to control.
        entity_id: EntityId,
    },
    /// Revoke a Player's control of an Entity.
    RevokeEntityControl {
        /// Action identity.
        action_id: ActionId,
        /// Player losing control.
        player_id: PlayerId,
        /// Entity previously controlled.
        entity_id: EntityId,
    },
    /// Transfer control of an Entity from one Player to another.
    TransferEntityControl {
        /// Action identity.
        action_id: ActionId,
        /// Player currently holding control.
        from_player_id: PlayerId,
        /// Player receiving control.
        to_player_id: PlayerId,
        /// Entity whose control is transferred.
        entity_id: EntityId,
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
            | Self::CancelSchedule { action_id, .. }
            | Self::CreatePlayer { action_id, .. }
            | Self::CreatePersona { action_id, .. }
            | Self::GrantEntityControl { action_id, .. }
            | Self::RevokeEntityControl { action_id, .. }
            | Self::TransferEntityControl { action_id, .. } => *action_id,
        }
    }
}

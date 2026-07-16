//! Domain Actions for Milestones 1–12.

use nexus_core::{
    AccountId, ActionId, BoundaryId, EntityId, PlayerId, Revision, ScheduleId, WorldTime,
};

/// Maturation delay in World Time units after planting a sapling.
pub const SAPLING_MATURATION_DELAY: u64 = 3;

/// World Time units after a Tree is harvested before a replacement Sapling is planted.
///
/// With the default ticker (`NEXUS_TICK_MS=1000`), this is ~10 seconds of wall time
/// before the Sapling appears; maturation then takes [`SAPLING_MATURATION_DELAY`] more ticks.
pub const FOREST_REGROWTH_DELAY: u64 = 10;

/// Default number of harvestable Trees the Living World host ensures in the forest.
pub const FOREST_TREE_TARGET: usize = 2;

/// World Time units required to complete a shelter build Process.
pub const SHELTER_BUILD_DELAY: u64 = 3;

/// World Time units required to complete a tree harvest Process.
pub const HARVEST_DELAY: u64 = 3;

/// World Time units before an unpaid Debt defaults.
pub const DEBT_DUE_DELAY: u64 = 3;

/// Hardcoded Recipe identity for the Milestone 9 shelter vertical slice.
pub const RECIPE_SHELTER_V1: &str = "shelter_v1";

/// Requested barter kind token for WoodBatch Offers.
pub const REQUESTED_KIND_WOOD: &str = "WoodBatch";

/// Hardcoded forest wolf definition identity (C1).
pub const CREATURE_FOREST_WOLF: &str = "forest_wolf";

/// Maximum health for [`CREATURE_FOREST_WOLF`].
pub const WOLF_MAX_HEALTH: u32 = 3;

/// Damage dealt by [`CREATURE_FOREST_WOLF`] Attacks.
pub const WOLF_ATTACK_DAMAGE: u32 = 1;

/// World Time ticks between Creature Attacks.
pub const WOLF_ATTACK_COOLDOWN: u64 = 2;

/// World Time ticks before a dead wolf respawns.
pub const WOLF_RESPAWN_DELAY: u64 = 5;

/// Maximum concurrent alive Creatures of the forest wolf definition.
pub const WOLF_MAX_ALIVE: usize = 1;

/// Default maximum health for Traveler Entities.
pub const TRAVELER_MAX_HEALTH: u32 = 5;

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
    /// Harvest a Tree into a WoodBatch held by a controlled Entity.
    HarvestTree {
        /// Action identity.
        action_id: ActionId,
        /// Tree to harvest.
        tree_id: EntityId,
        /// Entity performing the harvest (must be controlled when initiated_by is set).
        harvester_id: EntityId,
        /// External initiating Player when Client-authorized.
        initiated_by: Option<PlayerId>,
    },
    /// Acquire hardcoded shelter Recipe Knowledge for a controlled Entity.
    LearnShelterRecipe {
        /// Action identity.
        action_id: ActionId,
        /// Entity acquiring Knowledge.
        entity_id: EntityId,
        /// External initiating Player when Client-authorized.
        initiated_by: Option<PlayerId>,
    },
    /// Start a timed shelter build Process, consuming one WoodBatch.
    StartBuildShelter {
        /// Action identity.
        action_id: ActionId,
        /// Builder Entity (must hold the wood batch).
        builder_id: EntityId,
        /// WoodBatch to consume.
        wood_batch_id: EntityId,
        /// External initiating Player when Client-authorized.
        initiated_by: Option<PlayerId>,
    },
    /// Cancel an in-progress Crafting Process without restoring consumed materials.
    CancelCraftingProcess {
        /// Action identity.
        action_id: ActionId,
        /// Process to cancel.
        process_id: EntityId,
        /// External initiating Player when Client-authorized.
        initiated_by: Option<PlayerId>,
    },
    /// Cancel an in-progress Harvest Process; the Tree remains.
    CancelHarvestProcess {
        /// Action identity.
        action_id: ActionId,
        /// Harvest Process to cancel.
        process_id: EntityId,
        /// External initiating Player when Client-authorized.
        initiated_by: Option<PlayerId>,
    },
    /// Teach shelter Recipe Knowledge to another Entity (not mastery).
    TeachShelterRecipe {
        /// Action identity.
        action_id: ActionId,
        /// Teacher Entity (must already know the Recipe).
        teacher_id: EntityId,
        /// Learner Entity.
        learner_id: EntityId,
        /// External initiating Player when Client-authorized.
        initiated_by: Option<PlayerId>,
    },
    /// Observe an active shelter build to acquire Knowledge only.
    ObserveShelterBuild {
        /// Action identity.
        action_id: ActionId,
        /// Observer Entity.
        observer_id: EntityId,
        /// Active Crafting Process being observed.
        process_id: EntityId,
        /// External initiating Player when Client-authorized.
        initiated_by: Option<PlayerId>,
    },
    /// Register the default Builders Guild reputation policy.
    RegisterBuildersGuildPolicy {
        /// Action identity.
        action_id: ActionId,
    },
    /// Publish a new version of a reputation policy.
    PublishReputationPolicyVersion {
        /// Action identity.
        action_id: ActionId,
        /// Policy identity.
        policy_id: String,
        /// Completion evidence weight.
        complete_weight: i32,
        /// Cancellation evidence weight.
        cancel_weight: i32,
        /// Debt default evidence weight.
        debt_default_weight: i32,
    },
    /// Record a private reputation note about a subject.
    RecordPrivateReputationNote {
        /// Action identity.
        action_id: ActionId,
        /// Author Entity.
        author_id: EntityId,
        /// Subject Entity.
        subject_id: EntityId,
        /// Opaque label.
        label: String,
        /// External initiating Player when Client-authorized.
        initiated_by: Option<PlayerId>,
    },
    /// Create a village Market barter Offer for a held WoodBatch.
    CreateBarterOffer {
        /// Action identity.
        action_id: ActionId,
        /// Entity publishing the Offer.
        offerer_id: EntityId,
        /// Held batch being offered.
        offered_batch_id: EntityId,
        /// External initiating Player when Client-authorized.
        initiated_by: Option<PlayerId>,
    },
    /// Accept an open Market Offer, optionally deferring payment as Debt.
    AcceptOffer {
        /// Action identity.
        action_id: ActionId,
        /// Offer Entity to accept.
        offer_id: EntityId,
        /// Entity accepting the Offer.
        acceptor_id: EntityId,
        /// Held batch used as payment (immediate or owed).
        payment_batch_id: EntityId,
        /// When true, transfer offered goods now and create Debt for payment.
        deferred: bool,
        /// External initiating Player when Client-authorized.
        initiated_by: Option<PlayerId>,
    },
    /// Cancel an open Market Offer before acceptance.
    CancelOffer {
        /// Action identity.
        action_id: ActionId,
        /// Offer Entity to cancel.
        offer_id: EntityId,
        /// External initiating Player when Client-authorized.
        initiated_by: Option<PlayerId>,
    },
    /// Repay an outstanding Debt by transferring the owed batch.
    RepayDebt {
        /// Action identity.
        action_id: ActionId,
        /// Debt Entity to repay.
        debt_id: EntityId,
        /// Entity paying (must be the debtor).
        payer_id: EntityId,
        /// External initiating Player when Client-authorized.
        initiated_by: Option<PlayerId>,
    },
    /// Spawn a Creature from a hardcoded definition into a Boundary.
    SpawnCreature {
        /// Action identity.
        action_id: ActionId,
        /// Definition identity (for example [`CREATURE_FOREST_WOLF`]).
        definition_id: String,
        /// Boundary where the Creature appears.
        boundary_id: BoundaryId,
    },
    /// Remove a living Creature without death/loot (system cleanup).
    DespawnCreature {
        /// Action identity.
        action_id: ActionId,
        /// Creature to remove.
        entity_id: EntityId,
    },
    /// Attack a target Entity in the same Boundary.
    Attack {
        /// Action identity.
        action_id: ActionId,
        /// Attacking Entity (Traveler or Creature).
        attacker_id: EntityId,
        /// Target Entity.
        target_id: EntityId,
        /// External initiating Player when Client-authorized.
        initiated_by: Option<PlayerId>,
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
            | Self::TransferEntityControl { action_id, .. }
            | Self::HarvestTree { action_id, .. }
            | Self::LearnShelterRecipe { action_id, .. }
            | Self::StartBuildShelter { action_id, .. }
            | Self::CancelCraftingProcess { action_id, .. }
            | Self::CancelHarvestProcess { action_id, .. }
            | Self::TeachShelterRecipe { action_id, .. }
            | Self::ObserveShelterBuild { action_id, .. }
            | Self::RegisterBuildersGuildPolicy { action_id, .. }
            | Self::PublishReputationPolicyVersion { action_id, .. }
            | Self::RecordPrivateReputationNote { action_id, .. }
            | Self::CreateBarterOffer { action_id, .. }
            | Self::AcceptOffer { action_id, .. }
            | Self::CancelOffer { action_id, .. }
            | Self::RepayDebt { action_id, .. }
            | Self::SpawnCreature { action_id, .. }
            | Self::DespawnCreature { action_id, .. }
            | Self::Attack { action_id, .. } => *action_id,
        }
    }
}

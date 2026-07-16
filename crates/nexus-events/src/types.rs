//! Authoritative Event payloads for Milestones 1–9.

use nexus_core::{
    AccountId, ActionId, BoundaryId, EntityId, EventId, PersonaId, PlayerId, ScheduleId, StreamId,
    WorldId, WorldTime,
};
use serde::{Deserialize, Serialize};

/// Stable type name for [`DomainEvent::WorldCreated`].
pub const EVENT_WORLD_CREATED: &str = "world.created";
/// Stable type name for [`DomainEvent::EntityCreated`].
pub const EVENT_ENTITY_CREATED: &str = "entity.created";
/// Stable type name for [`DomainEvent::EntityMoved`].
pub const EVENT_ENTITY_MOVED: &str = "entity.moved";
/// Stable type name for [`DomainEvent::SaplingPlanted`].
pub const EVENT_SAPLING_PLANTED: &str = "sapling.planted";
/// Stable type name for [`DomainEvent::ForestRegrowthScheduled`].
pub const EVENT_FOREST_REGROWTH_SCHEDULED: &str = "forest.regrowth_scheduled";
/// Stable type name for [`DomainEvent::SaplingCut`].
pub const EVENT_SAPLING_CUT: &str = "sapling.cut";
/// Stable type name for [`DomainEvent::SaplingMatured`].
pub const EVENT_SAPLING_MATURED: &str = "sapling.matured";
/// Stable type name for [`DomainEvent::ScheduleVoided`].
pub const EVENT_SCHEDULE_VOIDED: &str = "schedule.voided";
/// Stable type name for [`DomainEvent::ScheduleCancelled`].
pub const EVENT_SCHEDULE_CANCELLED: &str = "schedule.cancelled";
/// Stable type name for [`DomainEvent::WorldTimeAdvanced`].
pub const EVENT_WORLD_TIME_ADVANCED: &str = "world.time_advanced";
/// Stable type name for [`DomainEvent::PlayerCreated`].
pub const EVENT_PLAYER_CREATED: &str = "player.created";
/// Stable type name for [`DomainEvent::PersonaCreated`].
pub const EVENT_PERSONA_CREATED: &str = "persona.created";
/// Stable type name for [`DomainEvent::EntityControlGranted`].
pub const EVENT_ENTITY_CONTROL_GRANTED: &str = "entity.control_granted";
/// Stable type name for [`DomainEvent::EntityControlRevoked`].
pub const EVENT_ENTITY_CONTROL_REVOKED: &str = "entity.control_revoked";
/// Stable type name for [`DomainEvent::EntityControlTransferred`].
pub const EVENT_ENTITY_CONTROL_TRANSFERRED: &str = "entity.control_transferred";
/// Stable type name for [`DomainEvent::TreeHarvested`].
pub const EVENT_TREE_HARVESTED: &str = "tree.harvested";
/// Stable type name for [`DomainEvent::HarvestProcessStarted`].
pub const EVENT_HARVEST_PROCESS_STARTED: &str = "harvest.process_started";
/// Stable type name for [`DomainEvent::HarvestProcessCancelled`].
pub const EVENT_HARVEST_PROCESS_CANCELLED: &str = "harvest.process_cancelled";
/// Stable type name for [`DomainEvent::RecipeKnowledgeAcquired`].
pub const EVENT_RECIPE_KNOWLEDGE_ACQUIRED: &str = "recipe.knowledge_acquired";
/// Stable type name for [`DomainEvent::CraftingProcessStarted`].
pub const EVENT_CRAFTING_PROCESS_STARTED: &str = "crafting.process_started";
/// Stable type name for [`DomainEvent::CraftingProcessCancelled`].
pub const EVENT_CRAFTING_PROCESS_CANCELLED: &str = "crafting.process_cancelled";
/// Stable type name for [`DomainEvent::CraftingProcessCompleted`].
pub const EVENT_CRAFTING_PROCESS_COMPLETED: &str = "crafting.process_completed";
/// Stable type name for [`DomainEvent::ReputationPolicyRegistered`].
pub const EVENT_REPUTATION_POLICY_REGISTERED: &str = "reputation.policy_registered";
/// Stable type name for [`DomainEvent::ReputationPolicyVersionPublished`].
pub const EVENT_REPUTATION_POLICY_VERSION_PUBLISHED: &str = "reputation.policy_version_published";
/// Stable type name for [`DomainEvent::PrivateReputationNoteRecorded`].
pub const EVENT_PRIVATE_REPUTATION_NOTE_RECORDED: &str = "reputation.private_note_recorded";
/// Stable type name for [`DomainEvent::OfferCreated`].
pub const EVENT_OFFER_CREATED: &str = "market.offer_created";
/// Stable type name for [`DomainEvent::OfferAccepted`].
pub const EVENT_OFFER_ACCEPTED: &str = "market.offer_accepted";
/// Stable type name for [`DomainEvent::OfferCancelled`].
pub const EVENT_OFFER_CANCELLED: &str = "market.offer_cancelled";
/// Stable type name for [`DomainEvent::HoldingTransferred`].
pub const EVENT_HOLDING_TRANSFERRED: &str = "holding.transferred";
/// Stable type name for [`DomainEvent::ExchangeCompleted`].
pub const EVENT_EXCHANGE_COMPLETED: &str = "market.exchange_completed";
/// Stable type name for [`DomainEvent::DebtCreated`].
pub const EVENT_DEBT_CREATED: &str = "market.debt_created";
/// Stable type name for [`DomainEvent::DebtRepaid`].
pub const EVENT_DEBT_REPAID: &str = "market.debt_repaid";
/// Stable type name for [`DomainEvent::DebtDefaulted`].
pub const EVENT_DEBT_DEFAULTED: &str = "market.debt_defaulted";
/// Stable type name for [`DomainEvent::CreatureSpawned`].
pub const EVENT_CREATURE_SPAWNED: &str = "creature.spawned";
/// Stable type name for [`DomainEvent::AttackResolved`].
pub const EVENT_ATTACK_RESOLVED: &str = "combat.attack_resolved";
/// Stable type name for [`DomainEvent::DamageApplied`].
pub const EVENT_DAMAGE_APPLIED: &str = "combat.damage_applied";
/// Stable type name for [`DomainEvent::CreatureDied`].
pub const EVENT_CREATURE_DIED: &str = "creature.died";
/// Stable type name for [`DomainEvent::LootGenerated`].
pub const EVENT_LOOT_GENERATED: &str = "creature.loot_generated";
/// Stable type name for [`DomainEvent::CreatureDespawned`].
pub const EVENT_CREATURE_DESPAWNED: &str = "creature.despawned";
/// Stable type name for [`DomainEvent::CreatureRespawnScheduled`].
pub const EVENT_CREATURE_RESPAWN_SCHEDULED: &str = "creature.respawn_scheduled";

/// Payload schema version for Event envelopes.
pub const EVENT_SCHEMA_VERSION: u32 = 1;
/// Rule/version stamp recorded with each committed Event.
pub const EVENT_RULE_VERSION: u32 = 1;

/// Domain facts accepted by Resolution.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum DomainEvent {
    /// A World with the initial playable topology was created.
    WorldCreated {
        /// World identity.
        world_id: WorldId,
        /// World name.
        name: String,
        /// Village Boundary.
        village_id: BoundaryId,
        /// Forest Boundary.
        forest_id: BoundaryId,
    },
    /// An Entity was created inside a World Boundary.
    EntityCreated {
        /// World identity.
        world_id: WorldId,
        /// Entity identity.
        entity_id: EntityId,
        /// Entity name.
        name: String,
        /// Boundary where the Entity was created.
        boundary_id: BoundaryId,
    },
    /// An Entity moved from one Boundary to another.
    EntityMoved {
        /// World identity.
        world_id: WorldId,
        /// Entity identity.
        entity_id: EntityId,
        /// Source Boundary.
        from_boundary_id: BoundaryId,
        /// Destination Boundary.
        to_boundary_id: BoundaryId,
    },
    /// A sapling was planted and a maturation schedule was recorded.
    SaplingPlanted {
        /// World identity.
        world_id: WorldId,
        /// Sapling identity.
        entity_id: EntityId,
        /// Sapling name.
        name: String,
        /// Forest Boundary.
        boundary_id: BoundaryId,
        /// Schedule identity for maturation reevaluation.
        schedule_id: ScheduleId,
        /// Due World Time for reevaluation.
        matures_at: WorldTime,
        /// When set, completes a prior schedule (for example forest regrowth).
        #[serde(default)]
        completes_schedule_id: Option<ScheduleId>,
    },
    /// A harvested Tree site will receive a replacement Sapling after a delay.
    ForestRegrowthScheduled {
        /// World identity.
        world_id: WorldId,
        /// Regrowth schedule identity.
        schedule_id: ScheduleId,
        /// Boundary where the Sapling will appear.
        boundary_id: BoundaryId,
        /// Reserved Sapling identity.
        sapling_id: EntityId,
        /// Reserved maturation schedule for the Sapling.
        maturation_schedule_id: ScheduleId,
        /// Sapling display name.
        name: String,
        /// World Time when regrowth is due.
        due_at: WorldTime,
    },
    /// A sapling was cut before maturation.
    SaplingCut {
        /// World identity.
        world_id: WorldId,
        /// Sapling identity.
        entity_id: EntityId,
    },
    /// A sapling matured into a tree after due reevaluation.
    SaplingMatured {
        /// World identity.
        world_id: WorldId,
        /// Entity identity.
        entity_id: EntityId,
        /// Completed schedule identity.
        schedule_id: ScheduleId,
    },
    /// A due schedule produced no World change because Reality no longer matched.
    ScheduleVoided {
        /// World identity.
        world_id: WorldId,
        /// Schedule identity.
        schedule_id: ScheduleId,
        /// Stable reason.
        reason: String,
    },
    /// A pending schedule was cancelled before due reevaluation.
    ScheduleCancelled {
        /// World identity.
        world_id: WorldId,
        /// Schedule identity.
        schedule_id: ScheduleId,
    },
    /// World Time advanced independently of Client Actions.
    WorldTimeAdvanced {
        /// World identity.
        world_id: WorldId,
        /// New World Time.
        to: WorldTime,
    },
    /// An external Player was created for World participation.
    PlayerCreated {
        /// World identity.
        world_id: WorldId,
        /// Player identity.
        player_id: PlayerId,
        /// Opaque Account boundary.
        account_id: AccountId,
        /// Diagnostic display name.
        display_name: String,
    },
    /// A Persona was created for a Player.
    PersonaCreated {
        /// World identity.
        world_id: WorldId,
        /// Persona identity.
        persona_id: PersonaId,
        /// Owning Player.
        player_id: PlayerId,
        /// Presentation name.
        name: String,
    },
    /// A Player was granted control of an Entity.
    EntityControlGranted {
        /// World identity.
        world_id: WorldId,
        /// Player receiving control.
        player_id: PlayerId,
        /// Controlled Entity.
        entity_id: EntityId,
    },
    /// A Player's control of an Entity was revoked.
    EntityControlRevoked {
        /// World identity.
        world_id: WorldId,
        /// Player losing control.
        player_id: PlayerId,
        /// Entity previously controlled.
        entity_id: EntityId,
    },
    /// Control of an Entity transferred between Players.
    EntityControlTransferred {
        /// World identity.
        world_id: WorldId,
        /// Player previously holding control.
        from_player_id: PlayerId,
        /// Player receiving control.
        to_player_id: PlayerId,
        /// Controlled Entity.
        entity_id: EntityId,
    },
    /// A timed Harvest Process started against a Tree.
    HarvestProcessStarted {
        /// World identity.
        world_id: WorldId,
        /// Harvest Process Entity.
        process_id: EntityId,
        /// Tree being harvested (remains until completion).
        tree_id: EntityId,
        /// Harvester Entity.
        harvester_id: EntityId,
        /// Reserved WoodBatch identity (created only on completion).
        wood_batch_id: EntityId,
        /// Completion schedule identity.
        schedule_id: ScheduleId,
        /// Due World Time for completion reevaluation.
        completes_at: WorldTime,
        /// Boundary where the Process occurs.
        boundary_id: BoundaryId,
    },
    /// A Harvest Process was cancelled before completion.
    HarvestProcessCancelled {
        /// World identity.
        world_id: WorldId,
        /// Harvest Process Entity.
        process_id: EntityId,
        /// Cancelled schedule identity.
        schedule_id: ScheduleId,
        /// Harvester who initiated the Process.
        harvester_id: EntityId,
    },
    /// A Tree was harvested into a WoodBatch.
    TreeHarvested {
        /// World identity.
        world_id: WorldId,
        /// Harvested Tree (removed).
        tree_id: EntityId,
        /// Created WoodBatch.
        wood_batch_id: EntityId,
        /// Entity holding the batch.
        harvester_id: EntityId,
        /// Boundary where harvest occurred.
        boundary_id: BoundaryId,
        /// Quantity of wood in the batch.
        quantity: u32,
        /// Harvest Process removed on completion (absent in pre-timed harvest Events).
        #[serde(default)]
        process_id: Option<EntityId>,
        /// Completed harvest schedule (absent in pre-timed harvest Events).
        #[serde(default)]
        schedule_id: Option<ScheduleId>,
    },
    /// An Entity acquired Recipe Knowledge.
    RecipeKnowledgeAcquired {
        /// World identity.
        world_id: WorldId,
        /// Entity that learned the Recipe.
        entity_id: EntityId,
        /// Recipe identity.
        recipe_id: String,
        /// Acquisition path (`direct`, `taught:<id>`, `observed:<id>`).
        #[serde(default = "default_knowledge_source")]
        source: String,
    },
    /// A Crafting Process started and consumed materials.
    CraftingProcessStarted {
        /// World identity.
        world_id: WorldId,
        /// Process Entity identity.
        process_id: EntityId,
        /// Recipe identity.
        recipe_id: String,
        /// Builder Entity that initiated the Process.
        initiator_id: EntityId,
        /// Consumed WoodBatch identity (provenance).
        consumed_batch_id: EntityId,
        /// Reserved Shelter identity (exists only after completion).
        shelter_id: EntityId,
        /// Completion schedule identity.
        schedule_id: ScheduleId,
        /// Due World Time for completion reevaluation.
        completes_at: WorldTime,
        /// Boundary where the Process occurs.
        boundary_id: BoundaryId,
    },
    /// A Crafting Process was cancelled before completion.
    CraftingProcessCancelled {
        /// World identity.
        world_id: WorldId,
        /// Process Entity identity.
        process_id: EntityId,
        /// Cancelled schedule identity.
        schedule_id: ScheduleId,
        /// Builder who initiated the cancelled Process.
        #[serde(default = "default_entity_id")]
        initiator_id: EntityId,
    },
    /// A Crafting Process completed and produced an output Entity.
    CraftingProcessCompleted {
        /// World identity.
        world_id: WorldId,
        /// Process Entity identity (removed on completion).
        process_id: EntityId,
        /// Completed schedule identity.
        schedule_id: ScheduleId,
        /// Produced Shelter Entity.
        shelter_id: EntityId,
        /// Builder Entity recorded as contributor.
        initiator_id: EntityId,
        /// Consumed WoodBatch identity (provenance).
        consumed_batch_id: EntityId,
        /// Recipe identity.
        recipe_id: String,
        /// Boundary where the Shelter exists.
        boundary_id: BoundaryId,
        /// Outcome quality derived from prior practice (1–3).
        #[serde(default = "default_shelter_quality")]
        quality: u8,
    },
    /// A reputation policy was registered.
    ReputationPolicyRegistered {
        /// World identity.
        world_id: WorldId,
        /// Policy identity.
        policy_id: String,
        /// Policy version.
        version: u32,
        /// Context name.
        context: String,
        /// Completion evidence weight.
        complete_weight: i32,
        /// Cancellation evidence weight.
        cancel_weight: i32,
        /// Debt default evidence weight.
        debt_default_weight: i32,
    },
    /// A new reputation policy version was published.
    ReputationPolicyVersionPublished {
        /// World identity.
        world_id: WorldId,
        /// Policy identity.
        policy_id: String,
        /// New policy version.
        version: u32,
        /// Context name.
        context: String,
        /// Completion evidence weight.
        complete_weight: i32,
        /// Cancellation evidence weight.
        cancel_weight: i32,
        /// Debt default evidence weight.
        debt_default_weight: i32,
    },
    /// A private reputation note was recorded.
    PrivateReputationNoteRecorded {
        /// World identity.
        world_id: WorldId,
        /// Note identity.
        note_id: u64,
        /// Author Entity.
        author_id: EntityId,
        /// Subject Entity.
        subject_id: EntityId,
        /// Opaque label.
        label: String,
    },
    /// A Market barter Offer was created.
    OfferCreated {
        /// World identity.
        world_id: WorldId,
        /// Offer Entity identity.
        offer_id: EntityId,
        /// Offerer Entity.
        offerer_id: EntityId,
        /// Offered batch identity.
        offered_batch_id: EntityId,
        /// Requested kind token.
        requested_kind: String,
        /// Market Boundary.
        boundary_id: BoundaryId,
    },
    /// A Market Offer was accepted.
    OfferAccepted {
        /// World identity.
        world_id: WorldId,
        /// Offer Entity identity.
        offer_id: EntityId,
        /// Acceptor Entity.
        acceptor_id: EntityId,
        /// Whether payment was deferred as Debt.
        deferred: bool,
        /// Payment / owed batch identity.
        payment_batch_id: EntityId,
    },
    /// A Market Offer was cancelled before acceptance.
    OfferCancelled {
        /// World identity.
        world_id: WorldId,
        /// Offer Entity identity.
        offer_id: EntityId,
    },
    /// Holding of a material batch transferred between Entities.
    HoldingTransferred {
        /// World identity.
        world_id: WorldId,
        /// Batch identity.
        batch_id: EntityId,
        /// Previous holder.
        from_holder_id: EntityId,
        /// New holder.
        to_holder_id: EntityId,
    },
    /// A barter exchange fully settled (both legs transferred).
    ExchangeCompleted {
        /// World identity.
        world_id: WorldId,
        /// Offer that settled.
        offer_id: EntityId,
        /// Batch transferred from offerer.
        offered_batch_id: EntityId,
        /// Batch transferred from acceptor.
        payment_batch_id: EntityId,
        /// Offerer Entity.
        offerer_id: EntityId,
        /// Acceptor Entity.
        acceptor_id: EntityId,
    },
    /// A deferred Debt obligation was created.
    DebtCreated {
        /// World identity.
        world_id: WorldId,
        /// Debt Entity identity.
        debt_id: EntityId,
        /// Debtor Entity.
        debtor_id: EntityId,
        /// Creditor Entity.
        creditor_id: EntityId,
        /// Batch owed on repay.
        owed_batch_id: EntityId,
        /// Due schedule identity.
        schedule_id: ScheduleId,
        /// Due World Time.
        due_at: WorldTime,
        /// Boundary where Debt was created.
        boundary_id: BoundaryId,
    },
    /// A Debt was repaid.
    DebtRepaid {
        /// World identity.
        world_id: WorldId,
        /// Debt Entity identity.
        debt_id: EntityId,
        /// Cleared schedule identity.
        schedule_id: ScheduleId,
        /// Batch transferred to creditor.
        owed_batch_id: EntityId,
        /// Debtor Entity.
        debtor_id: EntityId,
        /// Creditor Entity.
        creditor_id: EntityId,
    },
    /// A Debt defaulted after due reevaluation.
    DebtDefaulted {
        /// World identity.
        world_id: WorldId,
        /// Debt Entity identity.
        debt_id: EntityId,
        /// Completed schedule identity.
        schedule_id: ScheduleId,
        /// Debtor Entity (reputation subject).
        debtor_id: EntityId,
        /// Creditor Entity.
        creditor_id: EntityId,
        /// Unpaid batch identity.
        owed_batch_id: EntityId,
    },
    /// A Creature was materialized from a definition.
    CreatureSpawned {
        /// World identity.
        world_id: WorldId,
        /// Creature Entity identity.
        entity_id: EntityId,
        /// Definition identity.
        definition_id: String,
        /// Display name.
        name: String,
        /// Spawn Boundary.
        boundary_id: BoundaryId,
        /// Maximum health.
        max_health: u32,
        /// When set, completes a prior respawn schedule.
        #[serde(default)]
        completes_schedule_id: Option<ScheduleId>,
    },
    /// An Attack Action was validated and resolved.
    AttackResolved {
        /// World identity.
        world_id: WorldId,
        /// Attacking Entity.
        attacker_id: EntityId,
        /// Target Entity.
        target_id: EntityId,
        /// Boundary where the Attack occurred.
        boundary_id: BoundaryId,
        /// Damage amount applied next.
        damage: u32,
    },
    /// Damage was applied to a target Entity.
    DamageApplied {
        /// World identity.
        world_id: WorldId,
        /// Damaged Entity.
        target_id: EntityId,
        /// Attacking Entity.
        attacker_id: EntityId,
        /// Damage amount.
        damage: u32,
        /// Remaining health after damage.
        health_after: u32,
    },
    /// A Creature reached zero health.
    CreatureDied {
        /// World identity.
        world_id: WorldId,
        /// Dead Creature.
        entity_id: EntityId,
        /// Killer Entity, if any.
        killer_id: EntityId,
        /// Boundary where death occurred.
        boundary_id: BoundaryId,
    },
    /// Simple loot was generated from a Creature death.
    LootGenerated {
        /// World identity.
        world_id: WorldId,
        /// Loot batch Entity identity.
        batch_id: EntityId,
        /// Display name for the batch.
        name: String,
        /// Holder Entity (killer) when present.
        holder_id: EntityId,
        /// Boundary of the loot.
        boundary_id: BoundaryId,
        /// Dead Creature that produced the loot.
        source_creature_id: EntityId,
    },
    /// A Creature Entity was removed from Reality.
    CreatureDespawned {
        /// World identity.
        world_id: WorldId,
        /// Removed Creature.
        entity_id: EntityId,
    },
    /// A Creature respawn was scheduled after death.
    CreatureRespawnScheduled {
        /// World identity.
        world_id: WorldId,
        /// Schedule identity.
        schedule_id: ScheduleId,
        /// Definition to respawn.
        definition_id: String,
        /// Boundary for the new Creature.
        boundary_id: BoundaryId,
        /// Reserved Entity identity for the new Creature.
        entity_id: EntityId,
        /// Due World Time.
        due_at: WorldTime,
    },
}

fn default_knowledge_source() -> String {
    "direct".into()
}

fn default_shelter_quality() -> u8 {
    1
}

fn default_entity_id() -> EntityId {
    EntityId::new(0)
}

impl DomainEvent {
    /// Returns the stable Event type name.
    #[must_use]
    pub const fn type_name(&self) -> &'static str {
        match self {
            Self::WorldCreated { .. } => EVENT_WORLD_CREATED,
            Self::EntityCreated { .. } => EVENT_ENTITY_CREATED,
            Self::EntityMoved { .. } => EVENT_ENTITY_MOVED,
            Self::SaplingPlanted { .. } => EVENT_SAPLING_PLANTED,
            Self::ForestRegrowthScheduled { .. } => EVENT_FOREST_REGROWTH_SCHEDULED,
            Self::SaplingCut { .. } => EVENT_SAPLING_CUT,
            Self::SaplingMatured { .. } => EVENT_SAPLING_MATURED,
            Self::ScheduleVoided { .. } => EVENT_SCHEDULE_VOIDED,
            Self::ScheduleCancelled { .. } => EVENT_SCHEDULE_CANCELLED,
            Self::WorldTimeAdvanced { .. } => EVENT_WORLD_TIME_ADVANCED,
            Self::PlayerCreated { .. } => EVENT_PLAYER_CREATED,
            Self::PersonaCreated { .. } => EVENT_PERSONA_CREATED,
            Self::EntityControlGranted { .. } => EVENT_ENTITY_CONTROL_GRANTED,
            Self::EntityControlRevoked { .. } => EVENT_ENTITY_CONTROL_REVOKED,
            Self::EntityControlTransferred { .. } => EVENT_ENTITY_CONTROL_TRANSFERRED,
            Self::HarvestProcessStarted { .. } => EVENT_HARVEST_PROCESS_STARTED,
            Self::HarvestProcessCancelled { .. } => EVENT_HARVEST_PROCESS_CANCELLED,
            Self::TreeHarvested { .. } => EVENT_TREE_HARVESTED,
            Self::RecipeKnowledgeAcquired { .. } => EVENT_RECIPE_KNOWLEDGE_ACQUIRED,
            Self::CraftingProcessStarted { .. } => EVENT_CRAFTING_PROCESS_STARTED,
            Self::CraftingProcessCancelled { .. } => EVENT_CRAFTING_PROCESS_CANCELLED,
            Self::CraftingProcessCompleted { .. } => EVENT_CRAFTING_PROCESS_COMPLETED,
            Self::ReputationPolicyRegistered { .. } => EVENT_REPUTATION_POLICY_REGISTERED,
            Self::ReputationPolicyVersionPublished { .. } => {
                EVENT_REPUTATION_POLICY_VERSION_PUBLISHED
            }
            Self::PrivateReputationNoteRecorded { .. } => EVENT_PRIVATE_REPUTATION_NOTE_RECORDED,
            Self::OfferCreated { .. } => EVENT_OFFER_CREATED,
            Self::OfferAccepted { .. } => EVENT_OFFER_ACCEPTED,
            Self::OfferCancelled { .. } => EVENT_OFFER_CANCELLED,
            Self::HoldingTransferred { .. } => EVENT_HOLDING_TRANSFERRED,
            Self::ExchangeCompleted { .. } => EVENT_EXCHANGE_COMPLETED,
            Self::DebtCreated { .. } => EVENT_DEBT_CREATED,
            Self::DebtRepaid { .. } => EVENT_DEBT_REPAID,
            Self::DebtDefaulted { .. } => EVENT_DEBT_DEFAULTED,
            Self::CreatureSpawned { .. } => EVENT_CREATURE_SPAWNED,
            Self::AttackResolved { .. } => EVENT_ATTACK_RESOLVED,
            Self::DamageApplied { .. } => EVENT_DAMAGE_APPLIED,
            Self::CreatureDied { .. } => EVENT_CREATURE_DIED,
            Self::LootGenerated { .. } => EVENT_LOOT_GENERATED,
            Self::CreatureDespawned { .. } => EVENT_CREATURE_DESPAWNED,
            Self::CreatureRespawnScheduled { .. } => EVENT_CREATURE_RESPAWN_SCHEDULED,
        }
    }
}

/// Immutable Event record stored in an append-only stream.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventRecord {
    /// Event identity.
    pub id: EventId,
    /// Action that caused this Event.
    pub action_id: ActionId,
    /// World scope.
    pub world_id: WorldId,
    /// Stream identity.
    pub stream_id: StreamId,
    /// Monotonic position inside the stream.
    pub stream_revision: u64,
    /// Global commit position assigned by the durable journal.
    pub commit_position: u64,
    /// World Time at which the fact became true.
    pub world_time: WorldTime,
    /// Wall-clock milliseconds when the Event was recorded.
    pub recorded_at_ms: u64,
    /// Payload schema version.
    pub schema_version: u32,
    /// Rule version active at commit time.
    pub rule_version: u32,
    /// Domain payload.
    pub payload: DomainEvent,
}

impl EventRecord {
    /// Creates an Event record with current schema/rule versions.
    #[must_use]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: EventId,
        action_id: ActionId,
        world_id: WorldId,
        stream_id: StreamId,
        stream_revision: u64,
        commit_position: u64,
        world_time: WorldTime,
        recorded_at_ms: u64,
        payload: DomainEvent,
    ) -> Self {
        Self {
            id,
            action_id,
            world_id,
            stream_id,
            stream_revision,
            commit_position,
            world_time,
            recorded_at_ms,
            schema_version: EVENT_SCHEMA_VERSION,
            rule_version: EVENT_RULE_VERSION,
            payload,
        }
    }

    /// Returns the stable Event type name.
    #[must_use]
    pub const fn type_name(&self) -> &'static str {
        self.payload.type_name()
    }
}

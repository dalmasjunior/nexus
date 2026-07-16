//! Observer-oriented protocol messages (Milestones 7–8).
//!
//! Wire transport remains newline-delimited JSON (`nexus-wire`). Message names
//! follow the roadmap observer protocol surface.

use serde::{Deserialize, Serialize};

/// Stable protocol name.
pub const PROTOCOL_NAME: &str = "nexus-wire";

/// Protocol version spoken by this crate.
///
/// Version 3 adds Player identity binding on Session open/ack (Milestone 8).
pub const PROTOCOL_VERSION: u32 = 3;

/// Messages sent by Clients to the runtime.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMessage {
    /// `protocol.hello`
    Hello {
        /// Client protocol version.
        protocol_version: u32,
    },
    /// `session.open`
    SessionOpen {
        /// Human-readable Client label for diagnostics.
        client_name: String,
        /// Optional Observer identity to resume across reconnect.
        #[serde(default)]
        observer_id: Option<u64>,
        /// Optional Player identity to resume across reconnect.
        #[serde(default)]
        player_id: Option<u64>,
    },
    /// `query.execute`
    QueryExecute {
        /// Client query correlation identity.
        query_id: u64,
        /// Stable query name (`look`, `action.outcome`).
        query: String,
        /// Optional Action identity for outcome resolution queries.
        #[serde(default)]
        action_id: Option<u64>,
    },
    /// `action.submit`
    ActionSubmit {
        /// Client-chosen Action identity for idempotency.
        action_id: u64,
        /// Submitted intention.
        action: ClientAction,
    },
    /// `subscription.create`
    SubscriptionCreate {
        /// Client subscription identity.
        subscription_id: u64,
        /// Last observed projection revision cursor, if any.
        #[serde(default)]
        cursor: Option<u64>,
    },
    /// Convenience for lost Action response resolution.
    ActionResolve {
        /// Client Action identity previously submitted.
        action_id: u64,
    },
    /// End the Session politely.
    SessionClose,
}

/// Client Action payload for `action.submit`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ClientAction {
    /// Move a controlled Entity by Boundary name.
    Move {
        /// Destination Boundary name.
        to_boundary: String,
        /// Expected projection/state revision.
        expected_revision: u64,
    },
    /// Revoke this Session Player's control of their controlled Entity.
    RevokeControl,
    /// Harvest a Tree in the current Boundary (timed Process).
    HarvestTree {
        /// Optional Tree Entity identity; omit when exactly one Tree is here.
        #[serde(default)]
        tree_id: Option<u64>,
    },
    /// Cancel the controlled Entity's in-progress harvest Process.
    CancelHarvestProcess,
    /// Learn the hardcoded shelter Recipe.
    LearnShelterRecipe,
    /// Start building a shelter from carried wood.
    StartBuildShelter,
    /// Cancel the controlled Entity's in-progress shelter build.
    CancelCraftingProcess,
    /// Teach shelter Recipe Knowledge to another traveler Entity id.
    TeachShelterRecipe {
        /// Learner Entity identity.
        learner_id: u64,
    },
    /// Observe the nearest active Crafting Process for Knowledge only.
    ObserveShelterBuild,
    /// Create a village Market Offer for carried wood.
    CreateBarterOffer,
    /// Accept a Market Offer with carried wood as payment.
    AcceptOffer {
        /// Offer Entity identity.
        offer_id: u64,
        /// When true, defer payment as Debt.
        #[serde(default)]
        deferred: bool,
    },
    /// Cancel an open Market Offer.
    CancelOffer {
        /// Offer Entity identity.
        offer_id: u64,
    },
    /// Repay an outstanding Debt.
    RepayDebt {
        /// Debt Entity identity.
        debt_id: u64,
    },
    /// Attack a Creature (or other combatant) in the same Boundary.
    Attack {
        /// Target Entity identity.
        target_id: u64,
    },
}

/// Messages sent by the runtime to Clients.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMessage {
    /// `protocol.hello` acknowledgement.
    HelloAck {
        /// Runtime protocol version.
        protocol_version: u32,
        /// Protocol name.
        protocol_name: String,
    },
    /// `session.open` acknowledgement.
    SessionOpened {
        /// Opaque Session identity (connection-scoped).
        session_id: u64,
        /// Stable Observer identity (survives reconnect).
        observer_id: u64,
        /// Stable Player identity (survives reconnect; not an Entity).
        player_id: u64,
    },
    /// `subscription.create` acknowledgement.
    SubscriptionCreated {
        /// Client subscription identity.
        subscription_id: u64,
        /// Current subscription cursor (projection revision).
        cursor: u64,
    },
    /// `projection.snapshot`
    ProjectionSnapshot {
        /// Observer identity for this projection.
        observer_id: u64,
        /// State revision represented by this projection.
        revision: u64,
        /// Authorized textual Representation.
        text: String,
    },
    /// `projection.delta`
    ProjectionDelta {
        /// Observer identity for this projection.
        observer_id: u64,
        /// Exclusive starting revision.
        from_revision: u64,
        /// Inclusive ending revision.
        to_revision: u64,
        /// Authorized textual Representation at `to_revision`.
        text: String,
    },
    /// `action.result`
    ActionResult {
        /// Action identity from the Client request.
        action_id: u64,
        /// Authoritative outcome.
        outcome: ActionOutcome,
    },
    /// `query.execute` result envelope.
    QueryResult {
        /// Query correlation identity.
        query_id: u64,
        /// Query-specific payload.
        result: QueryResultBody,
    },
    /// `error.response`
    Error {
        /// Safe Client-facing message.
        message: String,
    },
}

/// Body of a query result.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum QueryResultBody {
    /// Look/query projection snapshot.
    Projection {
        /// Projection revision.
        revision: u64,
        /// Authorized text.
        text: String,
    },
    /// Resolved Action outcome.
    ActionOutcome {
        /// Action identity.
        action_id: u64,
        /// Outcome, if known.
        outcome: Option<ActionOutcome>,
    },
}

/// Wire representation of Action outcomes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ActionOutcome {
    /// Action accepted and Events committed.
    Accepted,
    /// Duplicate Action identity replayed.
    Duplicate,
    /// Action rejected without becoming a World fact.
    Rejected {
        /// Stable rejection reason.
        reason: String,
    },
}

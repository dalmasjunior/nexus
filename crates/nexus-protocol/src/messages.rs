//! Observer-oriented protocol messages (nexus-wire v4).
//!
//! Wire transport remains newline-delimited JSON. Session identity uses
//! role + hashed resume credentials (ADR-0003).

use std::fmt;

use serde::{Deserialize, Serialize};

/// Stable protocol name.
pub const PROTOCOL_NAME: &str = "nexus-wire";

/// Protocol version spoken by this crate.
///
/// Version 4 introduces `SessionRole` and resume tokens (ADR-0003).
pub const PROTOCOL_VERSION: u32 = 4;

/// Session capability requested at open.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionRole {
    /// Creates/resumes a Player with optional control grant.
    Player,
    /// Query-only Observer; no Player, no control grant.
    Observer,
    /// External controller Client with allowlisted Actions when enabled.
    Controller,
}

/// How the Client authenticates the Session.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SessionCredential {
    /// Mint a new subject and one-time resume token.
    New,
    /// Resume a prior subject with its resume token.
    Resume {
        /// Player id (role Player) or Observer/Controller subject id.
        subject_id: u64,
        /// Observer id when resuming a Player Session that already had one.
        #[serde(default)]
        observer_id: Option<u64>,
        /// Raw resume token (never logged).
        token: String,
    },
}

impl fmt::Debug for SessionCredential {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::New => f.write_str("New"),
            Self::Resume {
                subject_id,
                observer_id,
                ..
            } => f
                .debug_struct("Resume")
                .field("subject_id", subject_id)
                .field("observer_id", observer_id)
                .field("token", &"<redacted>")
                .finish(),
        }
    }
}

/// Messages sent by Clients to the runtime.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[serde(deny_unknown_fields)]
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
        /// Requested Session role.
        role: SessionRole,
        /// New identity or resume credential.
        credential: SessionCredential,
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
#[serde(deny_unknown_fields)]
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
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[serde(deny_unknown_fields)]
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
        /// Stable Player identity when role is Player; absent for Observer.
        #[serde(default)]
        player_id: Option<u64>,
        /// One-time resume token; present only for `SessionCredential::New`.
        #[serde(default)]
        resume_token: Option<String>,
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

impl fmt::Debug for ServerMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HelloAck {
                protocol_version,
                protocol_name,
            } => f
                .debug_struct("HelloAck")
                .field("protocol_version", protocol_version)
                .field("protocol_name", protocol_name)
                .finish(),
            Self::SessionOpened {
                session_id,
                observer_id,
                player_id,
                resume_token,
            } => f
                .debug_struct("SessionOpened")
                .field("session_id", session_id)
                .field("observer_id", observer_id)
                .field("player_id", player_id)
                .field("resume_token", &resume_token.as_ref().map(|_| "<redacted>"))
                .finish(),
            Self::SubscriptionCreated {
                subscription_id,
                cursor,
            } => f
                .debug_struct("SubscriptionCreated")
                .field("subscription_id", subscription_id)
                .field("cursor", cursor)
                .finish(),
            Self::ProjectionSnapshot {
                observer_id,
                revision,
                text,
            } => f
                .debug_struct("ProjectionSnapshot")
                .field("observer_id", observer_id)
                .field("revision", revision)
                .field("text", text)
                .finish(),
            Self::ProjectionDelta {
                observer_id,
                from_revision,
                to_revision,
                text,
            } => f
                .debug_struct("ProjectionDelta")
                .field("observer_id", observer_id)
                .field("from_revision", from_revision)
                .field("to_revision", to_revision)
                .field("text", text)
                .finish(),
            Self::ActionResult { action_id, outcome } => f
                .debug_struct("ActionResult")
                .field("action_id", action_id)
                .field("outcome", outcome)
                .finish(),
            Self::QueryResult { query_id, result } => f
                .debug_struct("QueryResult")
                .field("query_id", query_id)
                .field("result", result)
                .finish(),
            Self::Error { message } => f.debug_struct("Error").field("message", message).finish(),
        }
    }
}

/// Body of a query result.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[serde(deny_unknown_fields)]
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
#[serde(deny_unknown_fields)]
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

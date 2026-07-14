//! Protocol messages for the first Client/runtime boundary.

use serde::{Deserialize, Serialize};

/// Stable protocol name.
pub const PROTOCOL_NAME: &str = "nexus-wire";

/// Protocol version spoken by this crate.
pub const PROTOCOL_VERSION: u32 = 1;

/// Messages sent by Clients to the runtime.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMessage {
    /// Negotiate protocol compatibility.
    Hello {
        /// Client protocol version.
        protocol_version: u32,
    },
    /// Open an observer/actor Session.
    SessionOpen {
        /// Human-readable Client label for diagnostics.
        client_name: String,
    },
    /// Request the current authorized projection snapshot.
    QueryLook,
    /// Submit a movement intention by Boundary name.
    ActionMove {
        /// Client-chosen Action identity for idempotency.
        action_id: u64,
        /// Destination Boundary name.
        to_boundary: String,
        /// Expected projection/state revision.
        expected_revision: u64,
    },
    /// End the Session politely.
    SessionClose,
}

/// Messages sent by the runtime to Clients.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMessage {
    /// Protocol negotiation accepted.
    HelloAck {
        /// Runtime protocol version.
        protocol_version: u32,
        /// Protocol name.
        protocol_name: String,
    },
    /// Session established.
    SessionOpened {
        /// Opaque Session identity.
        session_id: u64,
    },
    /// Authorized World projection snapshot.
    ProjectionSnapshot {
        /// State revision represented by this projection.
        revision: u64,
        /// Text projection suitable for terminal Clients.
        text: String,
    },
    /// Outcome of a submitted Action.
    ActionResult {
        /// Action identity from the Client request.
        action_id: u64,
        /// Authoritative outcome.
        outcome: ActionOutcome,
    },
    /// Protocol or authorization error.
    Error {
        /// Safe Client-facing message.
        message: String,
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

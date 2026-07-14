//! Action outcomes produced by Resolution.

use nexus_core::EventId;

/// Successful acceptance details.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AcceptedAction {
    /// Event identities committed for this Action.
    pub event_ids: Vec<EventId>,
}

/// Authoritative result of submitting an Action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActionResult {
    /// Resolution accepted the Action and committed Events.
    Accepted(AcceptedAction),
    /// The same Action identity was already processed.
    Duplicate(AcceptedAction),
    /// Resolution rejected the Action without establishing a World fact.
    Rejected {
        /// Stable rejection reason.
        reason: String,
    },
}

impl ActionResult {
    /// Returns true for freshly accepted Actions.
    #[must_use]
    pub const fn is_accepted(&self) -> bool {
        matches!(self, Self::Accepted(_))
    }

    /// Returns true when the Action was an idempotent replay.
    #[must_use]
    pub const fn is_duplicate(&self) -> bool {
        matches!(self, Self::Duplicate(_))
    }

    /// Returns true when Resolution rejected the Action.
    #[must_use]
    pub const fn is_rejected(&self) -> bool {
        matches!(self, Self::Rejected { .. })
    }

    /// Convenience constructor for rejection reasons.
    #[must_use]
    pub fn rejected(reason: impl Into<String>) -> Self {
        Self::Rejected {
            reason: reason.into(),
        }
    }
}

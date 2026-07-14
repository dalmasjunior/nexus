//! Reputation projections derived from Events (Milestone 11).

use nexus_core::EntityId;
use nexus_core::EventId;
use serde::{Deserialize, Serialize};

/// Stance produced by a reputation policy projection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReputationStance {
    /// No relevant evidence observed.
    Unknown,
    /// Evidence exists but is inconclusive under the policy.
    Insufficient,
    /// Net positive evidence under the policy.
    Positive,
    /// Net negative evidence under the policy.
    Negative,
}

/// Versioned reputation policy (not an authoritative universal score).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReputationPolicy {
    /// Policy identity.
    pub policy_id: String,
    /// Monotonic policy version.
    pub version: u32,
    /// Reputation context name.
    pub context: String,
    /// Weight applied to crafting completion evidence.
    pub complete_weight: i32,
    /// Weight applied to crafting cancellation evidence.
    pub cancel_weight: i32,
    /// Weight applied to debt default evidence.
    pub debt_default_weight: i32,
}

impl ReputationPolicy {
    /// Default Builders Guild construction reliability policy v1.
    #[must_use]
    pub fn builders_guild_v1() -> Self {
        Self {
            policy_id: "builders_guild".into(),
            version: 1,
            context: "construction_reliability".into(),
            complete_weight: 2,
            cancel_weight: -1,
            debt_default_weight: -2,
        }
    }
}

/// Private reputation note (never shown on public Lens).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrivateReputationNote {
    /// Note identity.
    pub note_id: u64,
    /// Author Entity.
    pub author_id: EntityId,
    /// Subject Entity.
    pub subject_id: EntityId,
    /// Opaque note label (not free-form secrets).
    pub label: String,
}

/// Explainable reputation projection for one subject under one policy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReputationProjection {
    /// Subject Entity.
    pub subject_id: EntityId,
    /// Policy identity.
    pub policy_id: String,
    /// Policy version used.
    pub policy_version: u32,
    /// Context name.
    pub context: String,
    /// Derived stance.
    pub stance: ReputationStance,
    /// Event identities cited as evidence.
    pub evidence_event_ids: Vec<EventId>,
}

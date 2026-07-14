//! Recipe Knowledge provenance (Milestone 10).

use nexus_core::EntityId;
use serde::{Deserialize, Serialize};

/// How an Entity acquired Recipe Knowledge.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum KnowledgeSource {
    /// Direct study / hardcoded learn Action.
    #[default]
    Direct,
    /// Taught by another Entity (Knowledge only, not mastery).
    Taught {
        /// Teacher Entity identity.
        teacher_id: EntityId,
    },
    /// Observed an active Crafting Process (Knowledge only, not mastery).
    Observed {
        /// Observed Process identity.
        process_id: EntityId,
    },
}

/// Maps prior completed practice count to shelter outcome quality.
#[must_use]
pub fn shelter_quality_from_practice(prior_completes: u32) -> u8 {
    match prior_completes {
        0 => 1,
        1 => 2,
        _ => 3,
    }
}

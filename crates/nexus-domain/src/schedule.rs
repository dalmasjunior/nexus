//! Scheduled consequences.
//!
//! A schedule is not a future fact. It is a pending reevaluation intention
//! reconstructed from history and executed through Resolution when due.

use nexus_core::{EntityId, ScheduleId, WorldTime};
use serde::{Deserialize, Serialize};

/// Kind of scheduled reevaluation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScheduleKind {
    /// Reevaluate whether a Sapling should mature into a Tree.
    MatureSapling {
        /// Sapling Entity under evaluation.
        sapling_id: EntityId,
    },
}

/// Pending scheduled consequence in materialized State.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduleRecord {
    /// Schedule identity.
    pub id: ScheduleId,
    /// World Time when reevaluation becomes due.
    pub due_at: WorldTime,
    /// Reevaluation kind.
    pub kind: ScheduleKind,
}

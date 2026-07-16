//! Scheduled consequences.
//!
//! A schedule is not a future fact. It is a pending reevaluation intention
//! reconstructed from history and executed through Resolution when due.

use nexus_core::{BoundaryId, EntityId, ScheduleId, WorldId, WorldTime};
use serde::{Deserialize, Serialize};

/// Kind of scheduled reevaluation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScheduleKind {
    /// Reevaluate whether a Sapling should mature into a Tree.
    MatureSapling {
        /// Sapling Entity under evaluation.
        sapling_id: EntityId,
    },
    /// Reevaluate whether a Crafting Process should complete.
    CompleteCraftingProcess {
        /// Process Entity under evaluation.
        process_id: EntityId,
        /// Reserved Shelter identity produced only on completion.
        shelter_id: EntityId,
        /// Builder recorded as contributor.
        initiator_id: EntityId,
        /// Consumed WoodBatch identity for provenance.
        consumed_batch_id: EntityId,
        /// Recipe identity for provenance.
        recipe_id: String,
    },
    /// Reevaluate whether a Harvest Process should complete.
    CompleteHarvest {
        /// Harvest Process Entity under evaluation.
        process_id: EntityId,
        /// Tree being harvested.
        tree_id: EntityId,
        /// Harvester Entity.
        harvester_id: EntityId,
        /// Reserved WoodBatch identity produced only on completion.
        wood_batch_id: EntityId,
    },
    /// Reevaluate whether a harvested Tree site should receive a replacement Sapling.
    RegrowForest {
        /// Boundary where the Sapling will be planted.
        boundary_id: BoundaryId,
        /// Reserved Sapling identity produced on due evaluation.
        sapling_id: EntityId,
        /// Reserved maturation schedule identity for the new Sapling.
        maturation_schedule_id: ScheduleId,
        /// Display name for the replacement Sapling.
        name: String,
    },
    /// Reevaluate whether a Debt has defaulted.
    DebtDue {
        /// Debt Entity under evaluation.
        debt_id: EntityId,
        /// Debtor recorded for reputation evidence.
        debtor_id: EntityId,
        /// Creditor awaiting payment.
        creditor_id: EntityId,
        /// Batch that remained unpaid.
        owed_batch_id: EntityId,
    },
    /// Reevaluate whether a Creature definition should respawn.
    CreatureRespawn {
        /// Definition identity to materialize.
        definition_id: String,
        /// Boundary where the new Creature appears.
        boundary_id: BoundaryId,
        /// Reserved Entity identity for the new Creature.
        entity_id: EntityId,
    },
}

/// Lifecycle status of a durable schedule.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScheduleStatus {
    /// Awaiting due-time reevaluation.
    Pending,
    /// Reevaluation produced a World fact (for example maturation).
    Completed,
    /// Reevaluation found Reality no longer matched.
    Voided,
    /// Explicitly cancelled before due evaluation.
    Cancelled,
}

impl ScheduleStatus {
    /// Stable storage/token name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Completed => "completed",
            Self::Voided => "voided",
            Self::Cancelled => "cancelled",
        }
    }

    /// Parses a storage/token name.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "pending" => Some(Self::Pending),
            "completed" => Some(Self::Completed),
            "voided" => Some(Self::Voided),
            "cancelled" => Some(Self::Cancelled),
            _ => None,
        }
    }

    /// Returns true when the schedule may still be evaluated.
    #[must_use]
    pub const fn is_pending(self) -> bool {
        matches!(self, Self::Pending)
    }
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

/// Durable schedule projection used for due queries and recovery.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DurableSchedule {
    /// Schedule identity.
    pub id: ScheduleId,
    /// World identity.
    pub world_id: WorldId,
    /// World Time when reevaluation becomes due.
    pub due_at: WorldTime,
    /// Reevaluation kind.
    pub kind: ScheduleKind,
    /// Durable lifecycle status.
    pub status: ScheduleStatus,
    /// Commit position of the last status-changing Event.
    pub updated_commit_position: u64,
}

impl DurableSchedule {
    /// Returns the in-memory pending record view.
    #[must_use]
    pub fn as_pending_record(&self) -> ScheduleRecord {
        ScheduleRecord {
            id: self.id,
            due_at: self.due_at,
            kind: self.kind.clone(),
        }
    }
}

/// Policy for recovering World Time and overdue schedules after downtime.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CatchUpPolicy {
    /// Do not advance World Time on open.
    None,
    /// Advance World Time from wall-clock downtime, then evaluate due schedules.
    WallClock {
        /// Milliseconds of wall time per World Time tick.
        tick_ms: u64,
        /// Safety cap on ticks applied in one recovery.
        max_ticks: u64,
    },
}

impl CatchUpPolicy {
    /// Default host policy: 1s per tick, at most one day of catch-up.
    #[must_use]
    pub const fn default_wall_clock() -> Self {
        Self::WallClock {
            tick_ms: 1_000,
            max_ticks: 86_400,
        }
    }

    /// Builds policy from environment (`NEXUS_CATCH_UP`, `NEXUS_TICK_MS`).
    #[must_use]
    pub fn from_env() -> Self {
        let disabled = std::env::var("NEXUS_CATCH_UP")
            .is_ok_and(|value| value == "0" || value.eq_ignore_ascii_case("none"));
        if disabled {
            return Self::None;
        }
        let tick_ms = std::env::var("NEXUS_TICK_MS")
            .ok()
            .and_then(|value| value.parse::<u64>().ok())
            .unwrap_or(1_000);
        if tick_ms == 0 {
            return Self::None;
        }
        Self::WallClock {
            tick_ms,
            max_ticks: 86_400,
        }
    }
}

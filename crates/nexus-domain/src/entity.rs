//! Entity lifecycle and records.

use nexus_core::{BoundaryId, EntityId};
use serde::{Deserialize, Serialize};

/// Lifecycle of an Entity inside World Reality.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntityLifecycle {
    /// Entity exists and may participate in Actions.
    Active,
}

/// Domain kind of an Entity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntityKind {
    /// Controllable traveler.
    Traveler,
    /// Immature plant awaiting maturation schedule.
    Sapling,
    /// Mature tree produced by schedule reevaluation.
    Tree,
    /// Material batch of harvested wood (Milestone 9).
    WoodBatch,
    /// In-progress crafting Process (Milestone 9).
    CraftingProcess,
    /// In-progress harvest Process (timed gathering).
    HarvestProcess,
    /// Persistent crafted shelter output (Milestone 9).
    Shelter,
    /// Open Market barter Offer (Milestone 12).
    MarketOffer,
    /// Deferred payment obligation (Milestone 12).
    Debt,
    /// Runtime-controlled hostile Creature (C0/C1).
    Creature,
}

/// Materialized Entity state.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntityRecord {
    /// Entity identity.
    pub id: EntityId,
    /// Display name.
    pub name: String,
    /// Domain kind.
    pub kind: EntityKind,
    /// Lifecycle state.
    pub lifecycle: EntityLifecycle,
    /// Current Boundary.
    pub boundary_id: BoundaryId,
}

impl EntityRecord {
    /// Creates an active Entity record.
    #[must_use]
    pub fn active(
        id: EntityId,
        name: impl Into<String>,
        kind: EntityKind,
        boundary_id: BoundaryId,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            kind,
            lifecycle: EntityLifecycle::Active,
            boundary_id,
        }
    }
}

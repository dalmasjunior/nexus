//! Entity lifecycle and records.

use nexus_core::{BoundaryId, EntityId};

/// Lifecycle of an Entity inside World Reality.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntityLifecycle {
    /// Entity exists and may participate in Actions.
    Active,
}

/// Domain kind of an Entity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntityKind {
    /// Controllable traveler.
    Traveler,
    /// Immature plant awaiting maturation schedule.
    Sapling,
    /// Mature tree produced by schedule reevaluation.
    Tree,
}

/// Materialized Entity state.
#[derive(Clone, Debug, PartialEq, Eq)]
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

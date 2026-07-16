//! Creature State for C0/C1 runtime-controlled Entities.

use nexus_core::{BoundaryId, EntityId, WorldTime};
use serde::{Deserialize, Serialize};

/// Materialized State for one Creature Entity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreatureRecord {
    /// Creature Entity identity.
    pub entity_id: EntityId,
    /// Hardcoded definition identity (for example `forest_wolf`).
    pub definition_id: String,
    /// Boundary where the Creature originated (leash / return).
    pub spawn_boundary_id: BoundaryId,
    /// Current health points.
    pub health: u32,
    /// Maximum health from the definition.
    pub max_health: u32,
    /// World Time of the last accepted Attack by this Creature, if any.
    #[serde(default)]
    pub last_attack_at: Option<WorldTime>,
}

//! Materialized World State.

use std::collections::{BTreeMap, BTreeSet};

use nexus_core::{BoundaryId, EntityId, Revision, ScheduleId, WorldId};
use serde::{Deserialize, Serialize};

use crate::entity::EntityRecord;
use crate::schedule::ScheduleRecord;
use crate::world::{BoundaryConnection, BoundaryRecord, WorldClock, WorldMetadata};

/// Authoritative materialization of one World.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldState {
    /// World metadata.
    pub metadata: WorldMetadata,
    /// Logical clock.
    pub clock: WorldClock,
    /// Current State revision.
    pub revision: Revision,
    /// Known Boundaries.
    pub boundaries: BTreeMap<BoundaryId, BoundaryRecord>,
    /// Undirected Boundary connections.
    pub connections: BTreeSet<BoundaryConnection>,
    /// Entities indexed by identity.
    pub entities: BTreeMap<EntityId, EntityRecord>,
    /// Pending scheduled consequences (not future facts).
    pub schedules: BTreeMap<ScheduleId, ScheduleRecord>,
}

impl WorldState {
    /// Returns the World identity.
    #[must_use]
    pub const fn world_id(&self) -> WorldId {
        self.metadata.id
    }

    /// Returns true when an Entity identity already exists.
    #[must_use]
    pub fn contains_entity(&self, entity_id: EntityId) -> bool {
        self.entities.contains_key(&entity_id)
    }

    /// Finds a Boundary by name (case-insensitive).
    #[must_use]
    pub fn boundary_by_name(&self, name: &str) -> Option<&BoundaryRecord> {
        self.boundaries
            .values()
            .find(|boundary| boundary.name.eq_ignore_ascii_case(name))
    }

    /// Returns true when two Boundaries are connected.
    #[must_use]
    pub fn are_connected(&self, from: BoundaryId, to: BoundaryId) -> bool {
        self.connections
            .iter()
            .any(|connection| connection.connects(from, to))
    }

    /// Returns the first traveler Entity, if any.
    #[must_use]
    pub fn primary_entity(&self) -> Option<&EntityRecord> {
        self.entities
            .values()
            .find(|entity| entity.kind == crate::entity::EntityKind::Traveler)
            .or_else(|| self.entities.values().next())
    }

    /// Formats a simple textual projection for diagnostics and terminal Clients.
    #[must_use]
    pub fn project_text(&self) -> String {
        let mut lines = Vec::new();
        lines.push(format!(
            "World {} ({})",
            self.metadata.name, self.metadata.id
        ));
        lines.push(format!("revision: {}", self.revision));
        lines.push(format!("world_time: {}", self.clock.time));
        lines.push("boundaries:".into());
        for boundary in self.boundaries.values() {
            lines.push(format!("  - {} ({})", boundary.name, boundary.id));
        }
        lines.push("connections:".into());
        for connection in &self.connections {
            let left = self
                .boundaries
                .get(&connection.a)
                .map_or("?", |b| b.name.as_str());
            let right = self
                .boundaries
                .get(&connection.b)
                .map_or("?", |b| b.name.as_str());
            lines.push(format!("  - {left} ↔ {right}"));
        }
        lines.push("entities:".into());
        if self.entities.is_empty() {
            lines.push("  (none)".into());
        } else {
            for entity in self.entities.values() {
                let here = self
                    .boundaries
                    .get(&entity.boundary_id)
                    .map_or("?", |b| b.name.as_str());
                lines.push(format!(
                    "  - {} ({:?}) ({}) @ {} [{:?}]",
                    entity.name, entity.kind, entity.id, here, entity.lifecycle
                ));
            }
        }
        lines.push("schedules:".into());
        if self.schedules.is_empty() {
            lines.push("  (none)".into());
        } else {
            for schedule in self.schedules.values() {
                lines.push(format!(
                    "  - {} due {} ({:?})",
                    schedule.id, schedule.due_at, schedule.kind
                ));
            }
        }
        lines.join("\n")
    }
}

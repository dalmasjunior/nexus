//! Observer Lens and authorized projections.
//!
//! Observers perceive Reality through a Lens. They never receive raw mutation APIs
//! or unfiltered internal State by default.

use serde::{Deserialize, Serialize};

use crate::state::WorldState;

/// How an Observer selects and filters Reality.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Lens {
    /// Embodied view bound to a traveler Entity in the World.
    Embodied {
        /// Controllable Entity name used to locate the body.
        entity_name: String,
    },
}

impl Lens {
    /// Default playable Lens for Living World.
    #[must_use]
    pub fn embodied_traveler() -> Self {
        Self::Embodied {
            entity_name: "traveler".into(),
        }
    }
}

impl WorldState {
    /// Builds an authorized textual projection for a Lens.
    ///
    /// Hidden internal details (foreign Entities, schedule internals) are omitted
    /// unless visible through the Lens context.
    #[must_use]
    pub fn project_for_lens(&self, lens: &Lens) -> String {
        match lens {
            Lens::Embodied { entity_name } => self.project_embodied(entity_name),
        }
    }

    #[allow(clippy::too_many_lines)]
    fn project_embodied(&self, entity_name: &str) -> String {
        let Some(body) = self
            .entities
            .values()
            .find(|entity| entity.name.eq_ignore_ascii_case(entity_name))
        else {
            return format!(
                "World {} ({})\nrevision: {}\n(no embodied entity '{entity_name}')",
                self.metadata.name, self.metadata.id, self.revision
            );
        };
        let here = self
            .boundaries
            .get(&body.boundary_id)
            .map_or("?", |boundary| boundary.name.as_str());

        let mut lines = Vec::new();
        lines.push(format!(
            "World {} ({})",
            self.metadata.name, self.metadata.id
        ));
        lines.push(format!("revision: {}", self.revision));
        lines.push(format!("world_time: {}", self.clock.time));
        lines.push(format!("you: {} ({:?}) @ {here}", body.name, body.kind));
        let carried = self.batches_held_by(body.id);
        if !carried.is_empty() {
            lines.push("carrying:".into());
            for batch_id in carried {
                if let Some(batch) = self.entities.get(&batch_id) {
                    lines.push(format!("  - {} ({:?})", batch.name, batch.kind));
                }
            }
        }
        let known: Vec<_> = self
            .knowledge
            .iter()
            .filter_map(|(entity_id, recipe_id)| {
                (*entity_id == body.id).then_some(recipe_id.as_str())
            })
            .collect();
        if !known.is_empty() {
            lines.push("knowledge:".into());
            for recipe_id in known {
                lines.push(format!("  - {recipe_id}"));
            }
        }
        lines.push("here:".into());
        for entity in self
            .entities
            .values()
            .filter(|entity| entity.boundary_id == body.boundary_id && entity.id != body.id)
        {
            match entity.kind {
                crate::entity::EntityKind::Shelter => {
                    let quality = self.shelter_quality.get(&entity.id).copied().unwrap_or(1);
                    lines.push(format!(
                        "  - {} ({:?}) quality={quality}",
                        entity.name, entity.kind
                    ));
                }
                crate::entity::EntityKind::MarketOffer => {
                    if let Some(offer) = self.market_offers.get(&entity.id) {
                        lines.push(format!(
                            "  - offer {} batch={} wants={}",
                            entity.id, offer.offered_batch_id, offer.requested_kind
                        ));
                    } else {
                        lines.push(format!("  - {} ({:?})", entity.name, entity.kind));
                    }
                }
                crate::entity::EntityKind::Debt => {
                    if let Some(debt) = self.debts.get(&entity.id) {
                        lines.push(format!(
                            "  - debt {} owes {} to {}",
                            entity.id, debt.owed_batch_id, debt.creditor_id
                        ));
                    } else {
                        lines.push(format!("  - {} ({:?})", entity.name, entity.kind));
                    }
                }
                _ => lines.push(format!("  - {} ({:?})", entity.name, entity.kind)),
            }
        }
        let practice = self.practice_count(body.id, crate::action::RECIPE_SHELTER_V1);
        if practice > 0 {
            lines.push(format!("practice: shelter_v1 completes={practice}"));
        }
        if !self
            .entities
            .values()
            .any(|entity| entity.boundary_id == body.boundary_id && entity.id != body.id)
        {
            lines.push("  (nothing else here)".into());
        }
        lines.push("exits:".into());
        let mut exits = Vec::new();
        for connection in &self.connections {
            if let Some(other) = connection_other(connection.a, connection.b, body.boundary_id) {
                if let Some(boundary) = self.boundaries.get(&other) {
                    exits.push(boundary.name.clone());
                }
            }
        }
        exits.sort();
        if exits.is_empty() {
            lines.push("  (none)".into());
        } else {
            for exit in exits {
                lines.push(format!("  - {exit}"));
            }
        }
        // Embodied Lens does not expose foreign Entities or schedule internals.
        lines.join("\n")
    }
}

fn connection_other(
    a: nexus_core::BoundaryId,
    b: nexus_core::BoundaryId,
    here: nexus_core::BoundaryId,
) -> Option<nexus_core::BoundaryId> {
    if a == here {
        Some(b)
    } else if b == here {
        Some(a)
    } else {
        None
    }
}

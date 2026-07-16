//! Observer Lens and authorized projections.
//!
//! Observers perceive Reality through a Lens. They never receive raw mutation APIs
//! or unfiltered internal State by default.

use std::collections::HashSet;

use nexus_core::PlayerId;
use serde::{Deserialize, Serialize};

use crate::action::{
    FOREST_REGROWTH_DELAY, HARVEST_DELAY, SHELTER_BUILD_DELAY, TRAVELER_MAX_HEALTH,
};
use crate::entity::EntityKind;
use crate::schedule::ScheduleKind;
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
        Self::embodied("traveler")
    }

    /// Embodied Lens bound to a named Entity.
    #[must_use]
    pub fn embodied(entity_name: impl Into<String>) -> Self {
        Self::Embodied {
            entity_name: entity_name.into(),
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
            Lens::Embodied { entity_name } => self.project_embodied(entity_name, None),
        }
    }

    /// Builds a Lens projection annotated with Session presence.
    ///
    /// Travelers whose controlling Player is not in `online_players` are marked
    /// `offline`. Entity and control still persist (reconnect / reclaim).
    #[must_use]
    pub fn project_for_lens_with_presence(
        &self,
        lens: &Lens,
        online_players: &HashSet<PlayerId>,
    ) -> String {
        match lens {
            Lens::Embodied { entity_name } => {
                self.project_embodied(entity_name, Some(online_players))
            }
        }
    }

    /// Returns the Player that currently controls `entity_id`, if any.
    #[must_use]
    pub fn controlling_player(&self, entity_id: nexus_core::EntityId) -> Option<PlayerId> {
        self.controls
            .iter()
            .find_map(|((player_id, controlled), _)| {
                (*controlled == entity_id).then_some(*player_id)
            })
    }

    #[allow(clippy::too_many_lines)]
    fn project_embodied(
        &self,
        entity_name: &str,
        online_players: Option<&HashSet<PlayerId>>,
    ) -> String {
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
        let you_health = self
            .health
            .get(&body.id)
            .copied()
            .unwrap_or(TRAVELER_MAX_HEALTH);
        lines.push(format!(
            "you: {}#{} ({:?}) health={you_health}/{TRAVELER_MAX_HEALTH} @ {here}",
            body.name,
            body.id.get(),
            body.kind
        ));
        let carried = self.batches_held_by(body.id);
        if !carried.is_empty() {
            lines.push("carrying:".into());
            for batch_id in carried {
                if let Some(batch) = self.entities.get(&batch_id) {
                    lines.push(format!(
                        "  - {}#{} ({:?})",
                        batch.name,
                        batch.id.get(),
                        batch.kind
                    ));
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

        let processes: Vec<_> = self
            .entities
            .values()
            .filter(|entity| {
                entity.boundary_id == body.boundary_id
                    && matches!(
                        entity.kind,
                        EntityKind::CraftingProcess | EntityKind::HarvestProcess
                    )
            })
            .collect();
        if !processes.is_empty() {
            lines.push("processes:".into());
            for process in processes {
                lines.extend(self.format_process_lines(process.id, process.kind));
            }
        }

        let regrowth: Vec<_> = self
            .schedules
            .values()
            .filter(|schedule| match &schedule.kind {
                ScheduleKind::RegrowForest { boundary_id, .. } => *boundary_id == body.boundary_id,
                _ => false,
            })
            .collect();
        if !regrowth.is_empty() {
            lines.push("regrowth:".into());
            let now = self.clock.time.get();
            for schedule in regrowth {
                let remaining = schedule.due_at.get().saturating_sub(now);
                if let ScheduleKind::RegrowForest { name, .. } = &schedule.kind {
                    lines.push(format!(
                        "  - {name} due in {remaining}/{FOREST_REGROWTH_DELAY} ticks"
                    ));
                }
            }
        }

        lines.push("here:".into());
        let mut saw_here = false;
        for entity in self.entities.values().filter(|entity| {
            entity.boundary_id == body.boundary_id
                && entity.id != body.id
                && !self.holdings.contains_key(&entity.id)
                && !matches!(
                    entity.kind,
                    EntityKind::CraftingProcess | EntityKind::HarvestProcess
                )
        }) {
            saw_here = true;
            let offline = entity.kind == EntityKind::Traveler
                && online_players.is_some_and(|online| {
                    self.controlling_player(entity.id)
                        .is_some_and(|player| !online.contains(&player))
                });
            let offline_suffix = if offline { " offline" } else { "" };
            match entity.kind {
                EntityKind::Creature => {
                    if let Some(creature) = self.creature_records.get(&entity.id) {
                        lines.push(format!(
                            "  - {}#{} ({:?}) health={}/{}",
                            entity.name,
                            entity.id.get(),
                            entity.kind,
                            creature.health,
                            creature.max_health
                        ));
                    } else {
                        lines.push(format!(
                            "  - {}#{} ({:?})",
                            entity.name,
                            entity.id.get(),
                            entity.kind
                        ));
                    }
                }
                EntityKind::Shelter => {
                    let quality = self.shelter_quality.get(&entity.id).copied().unwrap_or(1);
                    lines.push(format!(
                        "  - {}#{} ({:?}) quality={quality}",
                        entity.name,
                        entity.id.get(),
                        entity.kind
                    ));
                }
                EntityKind::MarketOffer => {
                    if let Some(offer) = self.market_offers.get(&entity.id) {
                        lines.push(format!(
                            "  - offer#{} batch={} wants={}",
                            entity.id.get(),
                            offer.offered_batch_id.get(),
                            offer.requested_kind
                        ));
                    } else {
                        lines.push(format!(
                            "  - {}#{} ({:?})",
                            entity.name,
                            entity.id.get(),
                            entity.kind
                        ));
                    }
                }
                EntityKind::Debt => {
                    if let Some(debt) = self.debts.get(&entity.id) {
                        lines.push(format!(
                            "  - debt#{} owes {} to {}",
                            entity.id.get(),
                            debt.owed_batch_id.get(),
                            debt.creditor_id.get()
                        ));
                    } else {
                        lines.push(format!(
                            "  - {}#{} ({:?})",
                            entity.name,
                            entity.id.get(),
                            entity.kind
                        ));
                    }
                }
                _ => lines.push(format!(
                    "  - {}#{} ({:?}){offline_suffix}",
                    entity.name,
                    entity.id.get(),
                    entity.kind
                )),
            }
        }
        if !saw_here {
            lines.push("  (nothing else here)".into());
        }
        let practice = self.practice_count(body.id, crate::action::RECIPE_SHELTER_V1);
        if practice > 0 {
            lines.push(format!("practice: shelter_v1 completes={practice}"));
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
        for exit in exits {
            lines.push(format!("  - {exit}"));
        }
        lines.join("\n")
    }

    fn format_process_lines(
        &self,
        process_id: nexus_core::EntityId,
        kind: EntityKind,
    ) -> Vec<String> {
        let now = self.clock.time.get();
        let schedule = self
            .schedules
            .values()
            .find(|schedule| match &schedule.kind {
                ScheduleKind::CompleteCraftingProcess {
                    process_id: scheduled,
                    ..
                }
                | ScheduleKind::CompleteHarvest {
                    process_id: scheduled,
                    ..
                } => *scheduled == process_id,
                _ => false,
            });
        let mut lines = Vec::new();
        match (kind, schedule.map(|schedule| &schedule.kind)) {
            (
                EntityKind::CraftingProcess,
                Some(ScheduleKind::CompleteCraftingProcess {
                    initiator_id,
                    recipe_id,
                    ..
                }),
            ) => {
                let due = schedule.expect("matched").due_at.get();
                let started = due.saturating_sub(SHELTER_BUILD_DELAY);
                let elapsed = now.saturating_sub(started).min(SHELTER_BUILD_DELAY);
                lines.push(format!("  - building {recipe_id} #{}", process_id.get()));
                lines.push(format!("    builder: {}", initiator_id.get()));
                lines.push(format!(
                    "    progress: {elapsed}/{SHELTER_BUILD_DELAY} ticks"
                ));
                lines.push(format!("    expected completion: WorldTime({due})"));
            }
            (
                EntityKind::HarvestProcess,
                Some(ScheduleKind::CompleteHarvest {
                    tree_id,
                    harvester_id,
                    ..
                }),
            ) => {
                let due = schedule.expect("matched").due_at.get();
                let started = due.saturating_sub(HARVEST_DELAY);
                let elapsed = now.saturating_sub(started).min(HARVEST_DELAY);
                lines.push(format!(
                    "  - harvesting tree #{} #{}",
                    tree_id.get(),
                    process_id.get()
                ));
                lines.push(format!("    harvester: {}", harvester_id.get()));
                lines.push(format!("    progress: {elapsed}/{HARVEST_DELAY} ticks"));
                lines.push(format!("    expected completion: WorldTime({due})"));
            }
            _ => {
                lines.push(format!("  - process #{} ({kind:?})", process_id.get()));
            }
        }
        lines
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

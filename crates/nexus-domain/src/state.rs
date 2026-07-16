//! Materialized World State.

use std::collections::{BTreeMap, BTreeSet};

use nexus_core::{BoundaryId, EntityId, PersonaId, PlayerId, Revision, ScheduleId, WorldId};
use serde::{Deserialize, Serialize};

use crate::creature::CreatureRecord;
use crate::entity::EntityRecord;
use crate::knowledge::KnowledgeSource;
use crate::market::{DebtRecord, MarketOfferRecord};
use crate::player::{ControlGrant, PersonaRecord, PlayerRecord};
use crate::reputation::{PrivateReputationNote, ReputationPolicy};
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
    /// External Players associated with this World (not Entities).
    #[serde(default)]
    pub players: BTreeMap<PlayerId, PlayerRecord>,
    /// Personas associated with Players.
    #[serde(default)]
    pub personas: BTreeMap<PersonaId, PersonaRecord>,
    /// Active Entity control grants keyed by (player, entity).
    #[serde(default, with = "crate::serde_maps::controls")]
    pub controls: BTreeMap<(PlayerId, EntityId), ControlGrant>,
    /// Recipe Knowledge held by Entities: (entity_id, recipe_id).
    #[serde(default)]
    pub knowledge: BTreeSet<(EntityId, String)>,
    /// Provenance for acquired Recipe Knowledge.
    #[serde(default, with = "crate::serde_maps::knowledge_source_map")]
    pub knowledge_source: BTreeMap<(EntityId, String), KnowledgeSource>,
    /// Completed practice counts keyed by (entity_id, recipe_id). Derived from history.
    #[serde(default, with = "crate::serde_maps::practice_counts_map")]
    pub practice_counts: BTreeMap<(EntityId, String), u32>,
    /// Shelter outcome quality keyed by shelter Entity identity.
    #[serde(default)]
    pub shelter_quality: BTreeMap<EntityId, u8>,
    /// Material batch holdings: batch Entity → holder Entity.
    #[serde(default)]
    pub holdings: BTreeMap<EntityId, EntityId>,
    /// Active reputation policies keyed by policy_id.
    #[serde(default)]
    pub reputation_policies: BTreeMap<String, ReputationPolicy>,
    /// Private reputation notes (never public Lens).
    #[serde(default)]
    pub private_reputation_notes: Vec<PrivateReputationNote>,
    /// Open Market Offers keyed by Offer Entity identity.
    #[serde(default)]
    pub market_offers: BTreeMap<EntityId, MarketOfferRecord>,
    /// Outstanding Debts keyed by Debt Entity identity.
    #[serde(default)]
    pub debts: BTreeMap<EntityId, DebtRecord>,
    /// Materialized Creature State keyed by Entity identity.
    #[serde(default)]
    pub creature_records: BTreeMap<EntityId, CreatureRecord>,
    /// Current health for non-Creature combatants (Travelers).
    #[serde(default)]
    pub health: BTreeMap<EntityId, u32>,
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

    /// Returns true when `player_id` currently controls `entity_id`.
    #[must_use]
    pub fn player_controls(&self, player_id: PlayerId, entity_id: EntityId) -> bool {
        self.controls.contains_key(&(player_id, entity_id))
    }

    /// Returns Entity identities currently controlled by a Player.
    #[must_use]
    pub fn entities_controlled_by(&self, player_id: PlayerId) -> Vec<EntityId> {
        self.controls
            .values()
            .filter(|grant| grant.player_id == player_id)
            .map(|grant| grant.entity_id)
            .collect()
    }

    /// Returns true when an Entity knows a Recipe.
    #[must_use]
    pub fn knows_recipe(&self, entity_id: EntityId, recipe_id: &str) -> bool {
        self.knowledge.contains(&(entity_id, recipe_id.to_owned()))
    }

    /// Returns the holder of a material batch, if any.
    #[must_use]
    pub fn holder_of(&self, batch_id: EntityId) -> Option<EntityId> {
        self.holdings.get(&batch_id).copied()
    }

    /// Returns material batches held by an Entity.
    #[must_use]
    pub fn batches_held_by(&self, holder_id: EntityId) -> Vec<EntityId> {
        self.holdings
            .iter()
            .filter_map(|(batch_id, holder)| (*holder == holder_id).then_some(*batch_id))
            .collect()
    }

    /// Returns completed practice count for a Recipe.
    #[must_use]
    pub fn practice_count(&self, entity_id: EntityId, recipe_id: &str) -> u32 {
        self.practice_counts
            .get(&(entity_id, recipe_id.to_owned()))
            .copied()
            .unwrap_or(0)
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
        lines.push("players:".into());
        if self.players.is_empty() {
            lines.push("  (none)".into());
        } else {
            for player in self.players.values() {
                lines.push(format!(
                    "  - {} ({}) account={}",
                    player.display_name, player.id, player.account_id
                ));
            }
        }
        lines.push("controls:".into());
        if self.controls.is_empty() {
            lines.push("  (none)".into());
        } else {
            for grant in self.controls.values() {
                lines.push(format!(
                    "  - {} controls {}",
                    grant.player_id, grant.entity_id
                ));
            }
        }
        lines.push("knowledge:".into());
        if self.knowledge.is_empty() {
            lines.push("  (none)".into());
        } else {
            for (entity_id, recipe_id) in &self.knowledge {
                lines.push(format!("  - {entity_id} knows {recipe_id}"));
            }
        }
        lines.push("holdings:".into());
        if self.holdings.is_empty() {
            lines.push("  (none)".into());
        } else {
            for (batch_id, holder_id) in &self.holdings {
                lines.push(format!("  - {holder_id} holds {batch_id}"));
            }
        }
        lines.join("\n")
    }
}

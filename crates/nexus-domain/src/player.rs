//! Player, Persona, and Entity control relationships (Milestone 8).

use nexus_core::{AccountId, EntityId, PersonaId, PlayerId};
use serde::{Deserialize, Serialize};

/// External Player identity persisted as World-associated participation state.
///
/// A Player is not an Entity. Control of Entities is recorded separately.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerRecord {
    /// Stable Player identity.
    pub id: PlayerId,
    /// Opaque Account boundary reference (no credentials).
    pub account_id: AccountId,
    /// Diagnostic display name.
    pub display_name: String,
}

/// Application-defined presentation identity associated with a Player.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersonaRecord {
    /// Stable Persona identity.
    pub id: PersonaId,
    /// Owning Player.
    pub player_id: PlayerId,
    /// Presentation name.
    pub name: String,
}

/// Explicit authorization for a Player to submit Actions through an Entity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ControlGrant {
    /// Player holding control.
    pub player_id: PlayerId,
    /// Controlled Entity.
    pub entity_id: EntityId,
}

impl ControlGrant {
    /// Creates a control grant.
    #[must_use]
    pub const fn new(player_id: PlayerId, entity_id: EntityId) -> Self {
        Self {
            player_id,
            entity_id,
        }
    }
}

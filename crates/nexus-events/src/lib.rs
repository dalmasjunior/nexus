//! Event model scaffolding.
//!
//! Events are immutable facts produced by accepted Resolution.
//! This crate intentionally stays thin in Milestone 0.

#![forbid(unsafe_code)]

use nexus_core::{EventId, WorldId};

/// Placeholder event envelope used to prove crate boundaries.
///
/// Milestone 1+ will replace this with the authoritative Event model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventEnvelope {
    /// Event identity.
    pub id: EventId,
    /// World scope.
    pub world_id: WorldId,
    /// Stable type name for the fact.
    pub type_name: &'static str,
}

impl EventEnvelope {
    /// Creates a new envelope.
    #[must_use]
    pub const fn new(id: EventId, world_id: WorldId, type_name: &'static str) -> Self {
        Self {
            id,
            world_id,
            type_name,
        }
    }
}

/// Crate identity used by dependents to verify workspace linkage.
pub const CRATE_NAME: &str = "nexus-events";

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_core::{EventId, WorldId};

    #[test]
    fn envelope_retains_identity() {
        let event = EventEnvelope::new(EventId::new(1), WorldId::new(1), "world.created");
        assert_eq!(event.type_name, "world.created");
        assert_eq!(CRATE_NAME, "nexus-events");
    }
}

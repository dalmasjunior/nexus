//! Domain concepts for Nexus.
//!
//! Domain rules belong here. Transport, persistence engines, and UI do not.

#![forbid(unsafe_code)]

use nexus_core::WorldId;

/// Minimal World descriptor used by the runtime bootstrap path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorldDescriptor {
    /// World identity.
    pub id: WorldId,
    /// Human-readable label for diagnostics and tests.
    pub name: String,
}

impl WorldDescriptor {
    /// Creates a World descriptor.
    #[must_use]
    pub fn new(id: WorldId, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
        }
    }
}

/// Crate identity used by dependents to verify workspace linkage.
pub const CRATE_NAME: &str = "nexus-domain";

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_core::WorldId;

    #[test]
    fn world_descriptor_retains_name() {
        let world = WorldDescriptor::new(WorldId::new(1), "seed");
        assert_eq!(world.name, "seed");
        assert_eq!(CRATE_NAME, "nexus-domain");
    }
}

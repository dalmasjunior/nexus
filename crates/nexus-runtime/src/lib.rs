//! Authoritative Nexus runtime orchestration.
//!
//! Milestone 0 only proves crate boundaries and a bootstrappable runtime handle.
//! EARST execution arrives in Milestone 2.

#![forbid(unsafe_code)]

use nexus_core::{NexusError, NexusResult, WorldId};
use nexus_domain::WorldDescriptor;
use tracing::{info, instrument};

/// Runtime handle for a single in-process Nexus World.
#[derive(Debug)]
pub struct Runtime {
    world: WorldDescriptor,
}

impl Runtime {
    /// Boots a minimal runtime around an existing World descriptor.
    #[instrument(skip(world), fields(world_id = %world.id, world_name = %world.name))]
    pub fn bootstrap(world: WorldDescriptor) -> NexusResult<Self> {
        if world.name.trim().is_empty() {
            return Err(NexusError::InvalidRequest("world name must not be empty"));
        }

        info!(crate = CRATE_NAME, "bootstrapping nexus runtime");
        Ok(Self { world })
    }

    /// Returns the World identity owned by this runtime.
    #[must_use]
    pub const fn world_id(&self) -> WorldId {
        self.world.id
    }

    /// Returns the World name.
    #[must_use]
    pub fn world_name(&self) -> &str {
        &self.world.name
    }
}

/// Crate identity used by dependents to verify workspace linkage.
pub const CRATE_NAME: &str = "nexus-runtime";

/// Returns the foundational crate names linked into the runtime graph.
#[must_use]
pub fn linked_crates() -> [&'static str; 4] {
    [
        nexus_core::CRATE_NAME,
        nexus_events::CRATE_NAME,
        nexus_domain::CRATE_NAME,
        CRATE_NAME,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_core::WorldId;

    #[test]
    fn bootstrap_rejects_empty_name() {
        let world = WorldDescriptor::new(WorldId::new(1), "   ");
        let error = Runtime::bootstrap(world).expect_err("empty name must fail");
        assert_eq!(
            error,
            NexusError::InvalidRequest("world name must not be empty")
        );
    }

    #[test]
    fn bootstrap_succeeds_for_named_world() {
        let world = WorldDescriptor::new(WorldId::new(1), "milestone-0");
        let runtime = Runtime::bootstrap(world).expect("bootstrap");
        assert_eq!(runtime.world_name(), "milestone-0");
        assert_eq!(
            linked_crates(),
            [
                "nexus-core",
                "nexus-events",
                "nexus-domain",
                "nexus-runtime"
            ]
        );
    }
}

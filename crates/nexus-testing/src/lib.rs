//! Shared test helpers for Nexus.
//!
//! This crate must not introduce graphical dependencies.

#![forbid(unsafe_code)]

use nexus_core::WorldId;
use nexus_domain::WorldDescriptor;
use nexus_runtime::Runtime;

/// Builds a deterministic runtime suitable for unit and integration tests.
#[must_use]
pub fn test_runtime(name: &str) -> Runtime {
    Runtime::bootstrap(WorldDescriptor::new(WorldId::new(1), name))
        .expect("test runtime bootstrap must succeed")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_runtime_is_named() {
        let runtime = test_runtime("fixture");
        assert_eq!(runtime.world_name(), "fixture");
    }
}

//! Foundational types and conventions for Nexus.
//!
//! `nexus-core` must remain free of application-specific gameplay and graphics.
//! Higher crates may depend on this crate; this crate must not depend on them.

#![forbid(unsafe_code)]

pub mod error;
pub mod ids;
pub mod result;

pub use error::NexusError;
pub use ids::{
    AccountId, ActionId, BoundaryId, EntityId, EventId, ObserverId, PersonaId, PlayerId, Revision,
    ScheduleId, SnapshotId, StreamId, WorldId, WorldTime,
};
pub use result::NexusResult;

/// Crate identity used by dependents to verify workspace linkage.
pub const CRATE_NAME: &str = "nexus-core";

/// Semantic version of the core crate, mirrored from Cargo package metadata.
pub const CRATE_VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crate_identity_is_stable() {
        assert_eq!(CRATE_NAME, "nexus-core");
        assert_eq!(CRATE_VERSION, env!("CARGO_PKG_VERSION"));
    }
}

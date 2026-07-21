//! Shared test helpers for Nexus.
//!
//! This crate must not introduce graphical dependencies.

#![forbid(unsafe_code)]

pub mod certification;
pub mod evidence;
pub mod invariants;
pub mod living_world_test;
pub mod waivers;

use nexus_core::ActionId;
use nexus_domain::Action;
use nexus_runtime::{ActionResult, Runtime};

/// Builds a playable Runtime containing village ↔ forest and one Entity.
#[must_use]
pub fn seeded_runtime(world_name: &str, entity_name: &str) -> Runtime {
    Runtime::bootstrap_playable(world_name, entity_name).expect("playable bootstrap")
}

/// Submits CreateWorld and returns the Action result.
pub fn create_world(runtime: &mut Runtime, action_id: u64, name: &str) -> ActionResult {
    runtime
        .submit(Action::CreateWorld {
            action_id: ActionId::new(action_id),
            name: name.into(),
        })
        .expect("create world action")
}

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_core::{BoundaryId, EntityId};

    #[test]
    fn seeded_runtime_is_playable() {
        let runtime = seeded_runtime("seed", "traveler");
        let state = runtime.state().expect("state");
        assert!(state.are_connected(BoundaryId::new(1), BoundaryId::new(2)));
        assert_eq!(state.entities[&EntityId::new(1)].name, "traveler");
        assert_eq!(
            state.entities[&EntityId::new(1)].boundary_id,
            BoundaryId::new(1)
        );
    }
}

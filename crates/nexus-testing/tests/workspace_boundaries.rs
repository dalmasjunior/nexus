//! Workspace integration tests for Milestone 0 crate boundaries.

use nexus_core::WorldId;
use nexus_domain::WorldDescriptor;
use nexus_runtime::{Runtime, linked_crates};
use nexus_testing::test_runtime;

#[test]
fn runtime_depends_on_core_domain_and_events_through_public_api() {
    let runtime = Runtime::bootstrap(WorldDescriptor::new(WorldId::new(42), "integration"))
        .expect("bootstrap");

    assert_eq!(runtime.world_id(), WorldId::new(42));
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

#[test]
fn testing_crate_can_construct_runtime_fixture() {
    let runtime = test_runtime("fixture-world");
    assert_eq!(runtime.world_name(), "fixture-world");
}

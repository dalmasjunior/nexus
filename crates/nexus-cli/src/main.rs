//! Headless Nexus CLI.
//!
//! Milestone 0 only boots a minimal runtime and reports linked crates.

use nexus_core::WorldId;
use nexus_domain::WorldDescriptor;
use nexus_runtime::{Runtime, linked_crates};
use tracing::info;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let world = WorldDescriptor::new(WorldId::new(1), "milestone-0");
    let runtime = Runtime::bootstrap(world).expect("runtime bootstrap");

    info!(
        world_id = %runtime.world_id(),
        world_name = runtime.world_name(),
        "nexus runtime ready"
    );

    println!("Nexus Milestone 0");
    println!("world: {} ({})", runtime.world_name(), runtime.world_id());
    println!("linked crates:");
    for crate_name in linked_crates() {
        println!("  - {crate_name}");
    }
}

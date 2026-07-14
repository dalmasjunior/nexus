//! Living World application entrypoint.
//!
//! This binary is an application on top of Nexus, not part of the runtime core.
//! Milestone 0 keeps it as a headless bootstrap stub.

use nexus_core::WorldId;
use nexus_domain::WorldDescriptor;
use nexus_runtime::Runtime;
use tracing::info;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let world = WorldDescriptor::new(WorldId::new(1), "living-world");
    let runtime = Runtime::bootstrap(world).expect("runtime bootstrap");

    info!(
        world_id = %runtime.world_id(),
        "living world application bootstrap complete"
    );

    println!(
        "Living World application ready on world {} ({})",
        runtime.world_name(),
        runtime.world_id()
    );
}

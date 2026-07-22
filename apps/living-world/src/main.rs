//! Living World host process.
//!
//! This binary owns the authoritative Runtime and exposes it only through the
//! Nexus wire protocol. Clients connect; they never hold World State.

use std::env;

use living_world::serve;
use nexus_protocol::DEFAULT_BIND;
use tracing::info;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let bind = env::var("NEXUS_BIND").unwrap_or_else(|_| DEFAULT_BIND.to_owned());
    let data_dir = env::var("NEXUS_DATA_DIR").unwrap_or_else(|_| "data/living-world".into());
    info!(%bind, %data_dir, "starting Living World host");
    serve(&bind, &data_dir).expect("world server");
}

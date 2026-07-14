//! Living World host process.
//!
//! This binary owns the authoritative Runtime and exposes it only through the
//! Nexus wire protocol. Clients connect; they never hold World State.

mod server;

use std::env;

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
    info!(%bind, "starting Living World host");
    server::serve(&bind).expect("world server");
}

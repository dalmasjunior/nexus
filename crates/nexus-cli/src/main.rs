//! Nexus terminal Client.
//!
//! This process never owns World State. It connects to a Living World host and
//! interacts only through the wire protocol.

mod client;
mod repl;

use std::env;

use nexus_protocol::DEFAULT_BIND;
use tracing::info;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn")),
        )
        .init();

    let address = env::args()
        .nth(1)
        .unwrap_or_else(|| DEFAULT_BIND.to_owned());

    info!(%address, "connecting Nexus Client");
    let mut session = client::ClientSession::connect(&address).expect("connect to world host");
    session.handshake("nexus-cli").expect("session handshake");

    println!("Nexus Client connected to {address}");
    println!("You observe a remote World. Type `help` for commands.");
    println!();
    if let Some(projection) = session.last_projection() {
        println!("{projection}");
        println!();
    }

    repl::run(&mut session);
}

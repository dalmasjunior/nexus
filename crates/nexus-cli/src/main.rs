//! Nexus terminal Client.
//!
//! This process never owns World State. It connects to a Living World host and
//! interacts only through the wire protocol.

mod client;
mod repl;

use std::env;
use std::process::ExitCode;

use nexus_protocol::DEFAULT_BIND;
use tracing::info;

fn main() -> ExitCode {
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
    let mut session = match client::ClientSession::connect(&address) {
        Ok(session) => session,
        Err(error) => {
            eprintln!("failed to connect to {address}: {error}");
            eprintln!("is living-world running? try: cargo run -p living-world");
            return ExitCode::from(2);
        }
    };
    if let Err(error) = session.handshake("nexus-cli") {
        eprintln!("handshake failed: {error}");
        eprintln!("protocol mismatch? rebuild both host and Client (nexus-wire v4).");
        return ExitCode::from(3);
    }

    println!("Nexus Client connected to {address}");
    println!("{}", session.whoami());
    if session.resumed() {
        println!("credential: resumed from local file (token not shown)");
    } else {
        println!("credential: created and stored locally (token not shown)");
    }
    println!("Type `help` or `help <command>`. Commands: look, whoami, status, map, quit.");
    println!();
    if let Some(projection) = session.last_projection() {
        println!("{projection}");
        println!();
    }

    repl::run(&mut session);
    ExitCode::SUCCESS
}

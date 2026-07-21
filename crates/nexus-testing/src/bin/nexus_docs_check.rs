//! Validates registry documentation references and local workspace integrity.

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use nexus_testing::invariants::InvariantRegistry;

fn main() -> ExitCode {
    let root = env::args()
        .nth(1)
        .map_or_else(|| PathBuf::from("."), PathBuf::from);
    match InvariantRegistry::load_and_validate_workspace(&root) {
        Ok(registry) => {
            println!(
                "registry ok: {} invariants under {}",
                registry.invariant.len(),
                root.display()
            );
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("registry documentation validation failed: {error}");
            ExitCode::from(1)
        }
    }
}

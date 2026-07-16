//! Emits a local-workspace certification report from the Reality Invariant Registry.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, ExitCode};
use std::time::{SystemTime, UNIX_EPOCH};

use nexus_events::EVENT_SCHEMA_VERSION;
use nexus_protocol::{PROTOCOL_NAME, PROTOCOL_VERSION};
use nexus_testing::invariants::InvariantRegistry;
use serde::Serialize;

#[derive(Serialize)]
struct CertReport {
    certification_scope: String,
    runtime_version: String,
    git_sha: Option<String>,
    unix_timestamp: u64,
    protocol_name: String,
    protocol_version: u32,
    event_schema_version: u32,
    registry_schema_version: u32,
    invariants: Vec<InvariantStatus>,
    exit_code: i32,
}

#[derive(Serialize)]
struct InvariantStatus {
    id: String,
    certification_status: String,
    statement: String,
}

fn main() -> ExitCode {
    let out_dir = env::args()
        .nth(1)
        .map_or_else(|| PathBuf::from("target/certification"), PathBuf::from);
    if let Err(error) = fs::create_dir_all(&out_dir) {
        eprintln!("cannot create {}: {error}", out_dir.display());
        return ExitCode::from(2);
    }

    let registry = match InvariantRegistry::load_default() {
        Ok(registry) => registry,
        Err(error) => {
            eprintln!("registry validation failed: {error}");
            return ExitCode::from(1);
        }
    };

    let report = CertReport {
        certification_scope: registry.certification_scope.clone(),
        runtime_version: env!("CARGO_PKG_VERSION").into(),
        git_sha: git_sha(),
        unix_timestamp: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |duration| duration.as_secs()),
        protocol_name: PROTOCOL_NAME.into(),
        protocol_version: PROTOCOL_VERSION,
        event_schema_version: EVENT_SCHEMA_VERSION,
        registry_schema_version: registry.schema_version,
        invariants: registry
            .invariant
            .iter()
            .map(|entry| InvariantStatus {
                id: entry.id.clone(),
                certification_status: entry.certification_status.clone(),
                statement: entry.statement.clone(),
            })
            .collect(),
        exit_code: 0,
    };

    let path = out_dir.join("report.json");
    match serde_json::to_string_pretty(&report) {
        Ok(body) => {
            if let Err(error) = fs::write(&path, format!("{body}\n")) {
                eprintln!("write {}: {error}", path.display());
                return ExitCode::from(2);
            }
        }
        Err(error) => {
            eprintln!("serialize report: {error}");
            return ExitCode::from(2);
        }
    }

    println!("wrote {}", path.display());
    println!(
        "certification_scope={} invariants={}",
        report.certification_scope,
        report.invariants.len()
    );
    ExitCode::SUCCESS
}

fn git_sha() -> Option<String> {
    let output = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let sha = String::from_utf8(output.stdout).ok()?;
    let trimmed = sha.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

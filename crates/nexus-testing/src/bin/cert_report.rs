//! Emits a local-workspace certification report (Horizon V / M19).

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::{SystemTime, UNIX_EPOCH};

use nexus_domain::{SNAPSHOT_RULE_VERSION, SNAPSHOT_SCHEMA_VERSION};
use nexus_events::EVENT_SCHEMA_VERSION;
use nexus_protocol::{PROTOCOL_NAME, PROTOCOL_VERSION};
use nexus_testing::certification::{
    CorpusEvidence, InvariantResult, MigrationResult, ReplayHash, evaluate_invariant_gates,
    run_local_workspace_corpus,
};
use nexus_testing::evidence::{EvidenceResult, validate_evidence_bindings};
use nexus_testing::invariants::InvariantRegistry;
use nexus_testing::waivers::{WaiverRegistry, utc_today};
use serde::Serialize;
use sha2::{Digest, Sha256};

#[derive(Serialize)]
struct CertReport {
    certification_scope: String,
    runtime_version: String,
    git_sha: Option<String>,
    artifact_hash: String,
    unix_timestamp: u64,
    protocol_name: String,
    protocol_version: u32,
    event_schema_version: u32,
    snapshot_schema_version: u32,
    snapshot_rule_version: u32,
    registry_schema_version: u32,
    waived_stages: Vec<String>,
    waivers: Vec<WaiverRow>,
    evidence_results: Vec<EvidenceResult>,
    replay_hashes: Vec<ReplayHash>,
    migration_results: Vec<MigrationResult>,
    invariant_results: Vec<InvariantResult>,
    exit_code: i32,
}

#[derive(Clone, Serialize)]
struct WaiverRow {
    id: String,
    kind: String,
    target: String,
    expires: String,
    rationale: String,
}

#[derive(Serialize)]
struct EvidencePayload {
    certification_scope: String,
    runtime_version: String,
    git_sha: Option<String>,
    unix_timestamp: u64,
    protocol_name: String,
    protocol_version: u32,
    event_schema_version: u32,
    snapshot_schema_version: u32,
    snapshot_rule_version: u32,
    registry_schema_version: u32,
    waived_stages: Vec<String>,
    waivers: Vec<WaiverRow>,
    evidence_results: Vec<EvidenceResult>,
    replay_hashes: Vec<ReplayHash>,
    migration_results: Vec<MigrationResult>,
    invariant_results: Vec<InvariantResult>,
}

fn main() -> ExitCode {
    let out_dir = env::args()
        .nth(1)
        .map_or_else(|| PathBuf::from("target/certification"), PathBuf::from);
    if let Err(error) = fs::create_dir_all(&out_dir) {
        eprintln!("cannot create {}: {error}", out_dir.display());
        return ExitCode::from(2);
    }
    match build_report() {
        Ok(report) => write_report(&out_dir, &report),
        Err((code, message)) => {
            eprintln!("{message}");
            ExitCode::from(code)
        }
    }
}

fn build_report() -> Result<CertReport, (u8, String)> {
    let today = utc_today();
    let registry =
        InvariantRegistry::load_default().map_err(|error| (1, format!("registry: {error}")))?;
    let waivers =
        WaiverRegistry::load_default().map_err(|error| (1, format!("waivers: {error}")))?;
    let invariant_results = evaluate_invariant_gates(&registry, &waivers, &today)
        .map_err(|error| (1, format!("invariant gate failed: {error}")))?;
    let evidence_results = validate_evidence_bindings(&registry.evidence_map())
        .map_err(|error| (1, format!("evidence gate failed: {error}")))?;

    let corpus_dir = tempfile::tempdir().map_err(|error| (2, format!("tempdir: {error}")))?;
    let CorpusEvidence {
        replay_hashes,
        migration_results,
    } = run_local_workspace_corpus(corpus_dir.path())
        .map_err(|error| (1, format!("corpus failed: {error}")))?;

    let waived_stages = waivers.active_stage_targets(&today);
    let waiver_rows = waiver_rows(&waivers);
    let evidence = EvidencePayload {
        certification_scope: registry.certification_scope.clone(),
        runtime_version: env!("CARGO_PKG_VERSION").into(),
        git_sha: git_sha(),
        unix_timestamp: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |duration| duration.as_secs()),
        protocol_name: PROTOCOL_NAME.into(),
        protocol_version: PROTOCOL_VERSION,
        event_schema_version: EVENT_SCHEMA_VERSION,
        snapshot_schema_version: SNAPSHOT_SCHEMA_VERSION,
        snapshot_rule_version: SNAPSHOT_RULE_VERSION,
        registry_schema_version: registry.schema_version,
        waived_stages,
        waivers: waiver_rows,
        evidence_results,
        replay_hashes,
        migration_results,
        invariant_results,
    };
    let artifact_hash =
        hash_evidence(&evidence).map_err(|error| (2, format!("artifact hash: {error}")))?;
    Ok(CertReport {
        certification_scope: evidence.certification_scope,
        runtime_version: evidence.runtime_version,
        git_sha: evidence.git_sha,
        artifact_hash,
        unix_timestamp: evidence.unix_timestamp,
        protocol_name: evidence.protocol_name,
        protocol_version: evidence.protocol_version,
        event_schema_version: evidence.event_schema_version,
        snapshot_schema_version: evidence.snapshot_schema_version,
        snapshot_rule_version: evidence.snapshot_rule_version,
        registry_schema_version: evidence.registry_schema_version,
        waived_stages: evidence.waived_stages,
        waivers: evidence.waivers,
        evidence_results: evidence.evidence_results,
        replay_hashes: evidence.replay_hashes,
        migration_results: evidence.migration_results,
        invariant_results: evidence.invariant_results,
        exit_code: 0,
    })
}

fn write_report(out_dir: &Path, report: &CertReport) -> ExitCode {
    let path = out_dir.join("report.json");
    match serde_json::to_string_pretty(report) {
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
        "certification_scope={} invariants={} replay_hash={} waived_stages={}",
        report.certification_scope,
        report.invariant_results.len(),
        report
            .replay_hashes
            .first()
            .map_or("-", |row| row.hash.as_str()),
        report.waived_stages.join(",")
    );
    ExitCode::SUCCESS
}

fn waiver_rows(waivers: &WaiverRegistry) -> Vec<WaiverRow> {
    waivers
        .waiver
        .iter()
        .map(|entry| WaiverRow {
            id: entry.id.clone(),
            kind: entry.kind.clone(),
            target: entry.target.clone(),
            expires: entry.expires.clone(),
            rationale: entry.rationale.clone(),
        })
        .collect()
}

fn hash_evidence(evidence: &EvidencePayload) -> Result<String, String> {
    let body = serde_json::to_vec(evidence).map_err(|error| error.to_string())?;
    Ok(hex::encode(Sha256::digest(body)))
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

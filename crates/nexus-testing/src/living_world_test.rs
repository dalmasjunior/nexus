//! Minimal Living World Test laboratory (Horizon V / M20).

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use nexus_domain::canonical_state_hash;
use nexus_runtime::{AgentController, Runtime};
use serde::{Deserialize, Serialize};

use crate::certification::evaluate_invariant_gates;
use crate::invariants::InvariantRegistry;
use crate::waivers::{WaiverRegistry, utc_today};

/// Default durable lab data directory (gitignored under `/data`).
pub const DEFAULT_LWT_DATA_DIR: &str = "data/living-world-test";

/// Default ticks for a lab `run`.
pub const DEFAULT_TICK_COUNT: u64 = 50;

/// Laboratory report written by `nexus-lwt run` / `verify`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LabReport {
    pub lab_id: String,
    pub data_dir: String,
    pub git_sha: Option<String>,
    pub runtime_version: String,
    pub ticks_advanced: u64,
    pub event_count: usize,
    pub world_time: u64,
    pub state_hash: String,
    pub replay_hash: String,
    pub snapshot_count: usize,
    pub invariant_scan: ScanResult,
    pub recovery: String,
    pub gatherer_present: bool,
    pub builder_present: bool,
    pub exit_code: i32,
}

/// Result of the offline invariant scan.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ScanResult {
    pub status: String,
    pub notes: Vec<String>,
}

/// Resolves the lab data directory from env or default.
#[must_use]
pub fn data_dir_from_env() -> PathBuf {
    std::env::var("NEXUS_LWT_DATA_DIR")
        .map_or_else(|_| PathBuf::from(DEFAULT_LWT_DATA_DIR), PathBuf::from)
}

/// Journal path inside a lab data directory.
#[must_use]
pub fn journal_path(data_dir: &Path) -> PathBuf {
    data_dir.join("events.sqlite")
}

/// Seeds (or opens) the laboratory World and ensures playable topology + agents.
pub fn seed_lab(data_dir: &Path) -> Result<(), String> {
    fs::create_dir_all(data_dir).map_err(|error| format!("mkdir: {error}"))?;
    let path = journal_path(data_dir);
    let mut runtime = Runtime::open_or_bootstrap_sqlite(&path, "living-world-test", "traveler")
        .map_err(|error| format!("bootstrap: {error}"))?;
    runtime
        .ensure_harvestable_trees(Runtime::forest_tree_target())
        .map_err(|error| format!("trees: {error}"))?;
    runtime
        .ensure_builders_guild_policy()
        .map_err(|error| format!("guild: {error}"))?;
    runtime
        .ensure_gatherer()
        .map_err(|error| format!("gatherer: {error}"))?;
    runtime
        .ensure_builder()
        .map_err(|error| format!("builder: {error}"))?;
    if runtime
        .snapshot_count()
        .map_err(|error| format!("snapshot_count: {error}"))?
        == 0
    {
        runtime
            .create_snapshot()
            .map_err(|error| format!("snapshot: {error}"))?;
    }
    Ok(())
}

/// Advances World Time and steps Agent Controllers.
pub fn tick_lab(data_dir: &Path, count: u64) -> Result<u64, String> {
    let path = journal_path(data_dir);
    if !path.exists() {
        return Err(format!("lab journal missing at {}", path.display()));
    }
    let mut runtime = Runtime::open_sqlite(&path).map_err(|error| format!("open: {error}"))?;
    let mut agents = AgentController::default();
    let active = HashSet::new();
    let mut advanced = 0_u64;
    for _ in 0..count {
        runtime.tick().map_err(|error| format!("tick: {error}"))?;
        agents.step(&mut runtime, &active);
        advanced += 1;
    }
    Ok(advanced)
}

/// Verifies replay, snapshots, recovery, and invariant scan; returns a report.
pub fn verify_lab(data_dir: &Path, ticks_advanced: u64) -> Result<LabReport, String> {
    let path = journal_path(data_dir);
    if !path.exists() {
        return Err(format!("lab journal missing at {}", path.display()));
    }

    let registry =
        InvariantRegistry::load_default().map_err(|error| format!("registry: {error}"))?;
    let waivers = WaiverRegistry::load_default().map_err(|error| format!("waivers: {error}"))?;
    let today = utc_today();
    evaluate_invariant_gates(&registry, &waivers, &today)
        .map_err(|error| format!("invariant gate: {error}"))?;

    let (state_hash, replay_hash, event_count, world_time, snapshot_count, gatherer, builder) = {
        let runtime = Runtime::open_sqlite(&path).map_err(|error| format!("open: {error}"))?;
        let state = runtime
            .state()
            .ok_or_else(|| "missing state".to_owned())?
            .clone();
        let rebuilt = runtime
            .rebuild()
            .map_err(|error| format!("rebuild: {error}"))?;
        let state_hash =
            canonical_state_hash(&state).map_err(|error| format!("state hash: {error}"))?;
        let replay_hash =
            canonical_state_hash(&rebuilt).map_err(|error| format!("replay hash: {error}"))?;
        if state_hash != replay_hash {
            return Err(format!(
                "replay mismatch state={state_hash} rebuild={replay_hash}"
            ));
        }
        let snapshot_count = runtime
            .snapshot_count()
            .map_err(|error| format!("snapshots: {error}"))?;
        if snapshot_count == 0 {
            return Err("lab requires at least one Snapshot".into());
        }
        let gatherer = state
            .entities
            .values()
            .any(|entity| entity.name.eq_ignore_ascii_case("gatherer"));
        let builder = state
            .entities
            .values()
            .any(|entity| entity.name.eq_ignore_ascii_case("builder"));
        if !gatherer || !builder {
            return Err("lab requires gatherer and builder Entities".into());
        }
        if runtime.events().is_empty() {
            return Err("lab Event history is empty".into());
        }
        (
            state_hash,
            replay_hash,
            runtime.events().len(),
            state.clock.time.get(),
            snapshot_count,
            gatherer,
            builder,
        )
    };

    // Persistence recovery: reopen and compare hash.
    let recovery_hash = {
        let runtime =
            Runtime::open_sqlite(&path).map_err(|error| format!("recovery open: {error}"))?;
        let state = runtime
            .state()
            .ok_or_else(|| "missing state on recovery".to_owned())?;
        canonical_state_hash(state).map_err(|error| format!("recovery hash: {error}"))?
    };
    if recovery_hash != state_hash {
        return Err(format!(
            "recovery hash mismatch: before={state_hash} after={recovery_hash}"
        ));
    }

    let mut notes = vec![
        "foundational registry gates passed".into(),
        format!("events={event_count}"),
        format!("snapshots={snapshot_count}"),
        "gatherer+builder present".into(),
    ];
    if event_count < 2 {
        notes.push("warning: very short history".into());
    }

    Ok(LabReport {
        lab_id: "living-world-test".into(),
        data_dir: data_dir.display().to_string(),
        git_sha: git_sha(),
        runtime_version: env!("CARGO_PKG_VERSION").into(),
        ticks_advanced,
        event_count,
        world_time,
        state_hash,
        replay_hash,
        snapshot_count,
        invariant_scan: ScanResult {
            status: "pass".into(),
            notes,
        },
        recovery: "passed".into(),
        gatherer_present: gatherer,
        builder_present: builder,
        exit_code: 0,
    })
}

/// Full lab cycle: seed → tick → verify → write report.
pub fn run_lab(data_dir: &Path, tick_count: u64, report_path: &Path) -> Result<LabReport, String> {
    seed_lab(data_dir)?;
    let ticks = tick_lab(data_dir, tick_count)?;
    let report = verify_lab(data_dir, ticks)?;
    if let Some(parent) = report_path.parent() {
        fs::create_dir_all(parent).map_err(|error| format!("report mkdir: {error}"))?;
    }
    let body = serde_json::to_string_pretty(&report)
        .map_err(|error| format!("serialize report: {error}"))?;
    fs::write(report_path, format!("{body}\n"))
        .map_err(|error| format!("write report: {error}"))?;
    Ok(report)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn living_world_test_run_survives_seed_tick_verify() {
        let dir = tempfile::tempdir().expect("temp");
        let report_path = dir.path().join("lab-report.json");
        let report = run_lab(dir.path(), 20, &report_path).expect("run");
        assert_eq!(report.exit_code, 0);
        assert_eq!(report.state_hash, report.replay_hash);
        assert_eq!(report.recovery, "passed");
        assert!(report.gatherer_present && report.builder_present);
        assert!(report.snapshot_count >= 1);
        assert!(report_path.exists());
    }
}

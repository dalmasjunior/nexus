//! Living World Test laboratory (Horizon V / M20 deepen).

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use living_world::{AgentController, AgentRoster};
use nexus_domain::canonical_state_hash;
use nexus_runtime::Runtime;
use serde::{Deserialize, Serialize};

use crate::certification::evaluate_invariant_gates;
use crate::invariants::InvariantRegistry;
use crate::waivers::{WaiverRegistry, utc_today};

/// Default durable lab data directory (gitignored under `/data`).
pub const DEFAULT_LWT_DATA_DIR: &str = "data/living-world-test";

/// Default ticks for a lab `run` (deepen: higher continuous load).
pub const DEFAULT_TICK_COUNT: u64 = 80;

/// Extra standing Trees beyond the host forest target.
pub const LAB_EXTRA_TREES: usize = 4;

/// Additional named Travelers seeded for population (not full Agent FSMs).
pub const LAB_EXTRA_TRAVELERS: &[&str] = &["trader", "laborer-1", "laborer-2"];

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
    pub entity_count: usize,
    pub schedule_count: usize,
    pub journal_bytes: u64,
    pub tick_ms: u64,
    pub verify_ms: u64,
    pub state_hash: String,
    pub replay_hash: String,
    pub snapshot_count: usize,
    pub invariant_scan: ScanResult,
    pub recovery: String,
    pub chaos: String,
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
    let tree_target = Runtime::forest_tree_target().saturating_add(LAB_EXTRA_TREES);
    runtime
        .ensure_harvestable_trees(tree_target)
        .map_err(|error| format!("trees: {error}"))?;
    runtime
        .ensure_builders_guild_policy()
        .map_err(|error| format!("guild: {error}"))?;
    runtime
        .ensure_named_traveler("gatherer")
        .map_err(|error| format!("gatherer: {error}"))?;
    runtime
        .ensure_named_traveler("builder")
        .map_err(|error| format!("builder: {error}"))?;
    runtime
        .ensure_forest_creature()
        .map_err(|error| format!("creature: {error}"))?;
    for name in LAB_EXTRA_TRAVELERS {
        runtime
            .ensure_named_traveler(name)
            .map_err(|error| format!("traveler {name}: {error}"))?;
    }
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
    let roster = lab_agent_roster(&runtime);
    let mut agents = AgentController::with_roster(roster);
    let active = HashSet::new();
    let mut advanced = 0_u64;
    for _ in 0..count {
        runtime.tick().map_err(|error| format!("tick: {error}"))?;
        agents.step(&mut runtime, &active);
        advanced += 1;
    }
    Ok(advanced)
}

/// Drop Runtime mid-lab and reopen; require stable canonical hash (chaos cycle).
pub fn chaos_kill_reopen(data_dir: &Path) -> Result<String, String> {
    let path = journal_path(data_dir);
    if !path.exists() {
        return Err(format!("lab journal missing at {}", path.display()));
    }
    let hash_before = {
        let runtime =
            Runtime::open_sqlite(&path).map_err(|error| format!("chaos open: {error}"))?;
        let state = runtime
            .state()
            .ok_or_else(|| "missing state before chaos kill".to_owned())?;
        canonical_state_hash(state).map_err(|error| format!("chaos hash before: {error}"))?
    };
    // Process "kill": Runtime and journal handle are dropped at end of scope above.
    let hash_after = {
        let runtime =
            Runtime::open_sqlite(&path).map_err(|error| format!("chaos reopen: {error}"))?;
        let state = runtime
            .state()
            .ok_or_else(|| "missing state after chaos reopen".to_owned())?;
        let rebuilt = runtime
            .rebuild()
            .map_err(|error| format!("chaos rebuild: {error}"))?;
        let after =
            canonical_state_hash(state).map_err(|error| format!("chaos hash after: {error}"))?;
        let replay =
            canonical_state_hash(&rebuilt).map_err(|error| format!("chaos replay: {error}"))?;
        if after != replay {
            return Err(format!(
                "chaos replay mismatch after reopen: state={after} rebuild={replay}"
            ));
        }
        after
    };
    if hash_before != hash_after {
        return Err(format!(
            "chaos hash drift across kill/reopen: before={hash_before} after={hash_after}"
        ));
    }
    Ok("passed".into())
}

/// Verifies replay, snapshots, recovery, and invariant scan; returns a report.
pub fn verify_lab(data_dir: &Path, ticks_advanced: u64) -> Result<LabReport, String> {
    verify_lab_with_timings(data_dir, ticks_advanced, 0, "skipped")
}

struct LabMetrics {
    state_hash: String,
    replay_hash: String,
    event_count: usize,
    world_time: u64,
    snapshot_count: usize,
    entity_count: usize,
    schedule_count: usize,
    gatherer: bool,
    builder: bool,
}

fn collect_lab_metrics(path: &Path) -> Result<LabMetrics, String> {
    let runtime = Runtime::open_sqlite(path).map_err(|error| format!("open: {error}"))?;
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
    Ok(LabMetrics {
        state_hash,
        replay_hash,
        event_count: runtime.events().len(),
        world_time: state.clock.time.get(),
        snapshot_count,
        entity_count: state.entities.len(),
        schedule_count: state.schedules.len(),
        gatherer,
        builder,
    })
}

fn assert_recovery_hash(path: &Path, expected: &str) -> Result<(), String> {
    let runtime = Runtime::open_sqlite(path).map_err(|error| format!("recovery open: {error}"))?;
    let state = runtime
        .state()
        .ok_or_else(|| "missing state on recovery".to_owned())?;
    let recovery_hash =
        canonical_state_hash(state).map_err(|error| format!("recovery hash: {error}"))?;
    if recovery_hash != expected {
        return Err(format!(
            "recovery hash mismatch: before={expected} after={recovery_hash}"
        ));
    }
    Ok(())
}

fn verify_lab_with_timings(
    data_dir: &Path,
    ticks_advanced: u64,
    tick_ms: u64,
    chaos: &str,
) -> Result<LabReport, String> {
    let verify_started = Instant::now();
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

    let journal_bytes = fs::metadata(&path)
        .map(|meta| meta.len())
        .map_err(|error| format!("journal stat: {error}"))?;
    let metrics = collect_lab_metrics(&path)?;
    assert_recovery_hash(&path, &metrics.state_hash)?;

    let mut notes = vec![
        "foundational registry gates passed".into(),
        format!("events={}", metrics.event_count),
        format!("entities={}", metrics.entity_count),
        format!("schedules={}", metrics.schedule_count),
        format!("journal_bytes={journal_bytes}"),
        format!("snapshots={}", metrics.snapshot_count),
        "gatherer+builder present".into(),
        format!("chaos={chaos}"),
    ];
    if metrics.event_count < 2 {
        notes.push("warning: very short history".into());
    }

    let verify_ms = u64::try_from(verify_started.elapsed().as_millis()).unwrap_or(u64::MAX);

    Ok(LabReport {
        lab_id: "living-world-test".into(),
        data_dir: data_dir.display().to_string(),
        git_sha: git_sha(),
        runtime_version: env!("CARGO_PKG_VERSION").into(),
        ticks_advanced,
        event_count: metrics.event_count,
        world_time: metrics.world_time,
        entity_count: metrics.entity_count,
        schedule_count: metrics.schedule_count,
        journal_bytes,
        tick_ms,
        verify_ms,
        state_hash: metrics.state_hash,
        replay_hash: metrics.replay_hash,
        snapshot_count: metrics.snapshot_count,
        invariant_scan: ScanResult {
            status: "pass".into(),
            notes,
        },
        recovery: "passed".into(),
        chaos: chaos.into(),
        gatherer_present: metrics.gatherer,
        builder_present: metrics.builder,
        exit_code: 0,
    })
}

/// Full lab cycle: seed → tick → chaos kill/reopen → tick → verify → write report.
pub fn run_lab(data_dir: &Path, tick_count: u64, report_path: &Path) -> Result<LabReport, String> {
    seed_lab(data_dir)?;
    let first = tick_count / 2;
    let second = tick_count.saturating_sub(first);
    let tick_started = Instant::now();
    let ticks_first = tick_lab(data_dir, first)?;
    let chaos = chaos_kill_reopen(data_dir)?;
    let ticks_second = tick_lab(data_dir, second)?;
    let tick_ms = u64::try_from(tick_started.elapsed().as_millis()).unwrap_or(u64::MAX);
    let ticks = ticks_first + ticks_second;
    let report = verify_lab_with_timings(data_dir, ticks, tick_ms, &chaos)?;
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

fn lab_agent_roster(runtime: &Runtime) -> AgentRoster {
    let mut roster = AgentRoster::default();
    let Some(state) = runtime.state() else {
        return roster;
    };
    for entity in state.entities.values() {
        if entity.name.eq_ignore_ascii_case("gatherer") {
            roster.gatherers.push(entity.id);
        }
        if entity.name.eq_ignore_ascii_case("builder") {
            roster.builders.push(entity.id);
        }
    }
    roster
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
        assert_eq!(report.chaos, "passed");
        assert!(report.gatherer_present && report.builder_present);
        assert!(report.snapshot_count >= 1);
        assert!(report.entity_count >= 5);
        assert!(report.journal_bytes > 0);
        assert!(report_path.exists());
    }

    #[test]
    fn chaos_kill_reopen_keeps_canonical_hash() {
        let dir = tempfile::tempdir().expect("temp");
        seed_lab(dir.path()).expect("seed");
        tick_lab(dir.path(), 5).expect("tick");
        assert_eq!(chaos_kill_reopen(dir.path()).expect("chaos"), "passed");
    }
}

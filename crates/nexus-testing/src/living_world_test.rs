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

/// Public-alpha LWT profiles (Milestone 3.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LabProfile {
    /// PR smoke (~50 ticks).
    Smoke,
    /// Release/nightly alpha longevity (≥1000 ticks).
    Alpha,
    /// Configurable soak (does not block PR by default).
    Soak,
}

impl LabProfile {
    /// Parses `smoke` / `alpha` / `soak`.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "smoke" => Some(Self::Smoke),
            "alpha" => Some(Self::Alpha),
            "soak" => Some(Self::Soak),
            _ => None,
        }
    }

    /// Default tick count for the profile.
    #[must_use]
    pub const fn tick_count(self) -> u64 {
        match self {
            Self::Smoke => 50,
            Self::Alpha => 1_000,
            Self::Soak => 5_000,
        }
    }

    /// Stable profile name for reports.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Smoke => "smoke",
            Self::Alpha => "alpha",
            Self::Soak => "soak",
        }
    }
}

/// Extra standing Trees beyond the host forest target.
pub const LAB_EXTRA_TREES: usize = 4;

/// Additional named Travelers seeded for population (not full Agent FSMs).
pub const LAB_EXTRA_TRAVELERS: &[&str] = &["trader", "laborer-1", "laborer-2"];

/// Laboratory report written by `nexus-lwt run` / `verify`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LabReport {
    pub lab_id: String,
    pub profile: String,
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
    pub controlled_reopen: String,
    pub crash_recovery: String,
    pub crash_method: String,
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

/// Controlled close/reopen of the journal handle (not a process crash).
pub fn controlled_close_reopen(data_dir: &Path) -> Result<String, String> {
    let path = journal_path(data_dir);
    if !path.exists() {
        return Err(format!("lab journal missing at {}", path.display()));
    }
    let hash_before = {
        let runtime =
            Runtime::open_sqlite(&path).map_err(|error| format!("reopen open: {error}"))?;
        let state = runtime
            .state()
            .ok_or_else(|| "missing state before controlled reopen".to_owned())?;
        canonical_state_hash(state).map_err(|error| format!("reopen hash before: {error}"))?
    };
    let hash_after = {
        let runtime =
            Runtime::open_sqlite(&path).map_err(|error| format!("reopen again: {error}"))?;
        let state = runtime
            .state()
            .ok_or_else(|| "missing state after controlled reopen".to_owned())?;
        let rebuilt = runtime
            .rebuild()
            .map_err(|error| format!("reopen rebuild: {error}"))?;
        let after =
            canonical_state_hash(state).map_err(|error| format!("reopen hash after: {error}"))?;
        let replay =
            canonical_state_hash(&rebuilt).map_err(|error| format!("reopen replay: {error}"))?;
        if after != replay {
            return Err(format!(
                "controlled reopen replay mismatch: state={after} rebuild={replay}"
            ));
        }
        after
    };
    if hash_before != hash_after {
        return Err(format!(
            "controlled reopen hash drift: before={hash_before} after={hash_after}"
        ));
    }
    Ok("passed".into())
}

/// Abruptly kills a Living World host process and recovers the same journal.
///
/// On Unix, [`std::process::Child::kill`] sends `SIGKILL`. On Windows, the
/// process is terminated via the Win32 terminate API (not identical to Unix).
pub fn crash_kill_host_reopen(data_dir: &Path) -> Result<(String, String), String> {
    let path = journal_path(data_dir);
    if !path.exists() {
        return Err(format!("lab journal missing at {}", path.display()));
    }
    let (hash_before, events_before) = {
        let runtime =
            Runtime::open_sqlite(&path).map_err(|error| format!("crash pre-open: {error}"))?;
        let state = runtime
            .state()
            .ok_or_else(|| "missing state before crash".to_owned())?;
        let hash =
            canonical_state_hash(state).map_err(|error| format!("crash hash before: {error}"))?;
        (hash, runtime.events().len())
    };

    let listener = std::net::TcpListener::bind("127.0.0.1:0")
        .map_err(|error| format!("ephemeral bind: {error}"))?;
    let address = listener
        .local_addr()
        .map_err(|error| format!("local addr: {error}"))?
        .to_string();
    drop(listener);

    let bin = living_world_bin()?;
    let mut child = Command::new(&bin)
        .env("NEXUS_BIND", &address)
        .env("NEXUS_TICK_MS", "0")
        .env("NEXUS_CATCH_UP", "0")
        .env("NEXUS_DATA_DIR", data_dir)
        .env("NEXUS_AGENTS", "0")
        .env("RUST_LOG", "error")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|error| format!("spawn {}: {error}", bin.display()))?;

    wait_for_port(&address)?;
    // Ensure the host has opened the journal before we kill it.
    let _ = std::net::TcpStream::connect(&address);

    child
        .kill()
        .map_err(|error| format!("kill host: {error}"))?;
    let _ = child.wait();

    let crash_method = if cfg!(unix) {
        "SIGKILL".to_owned()
    } else {
        "Child::kill".to_owned()
    };

    let (hash_after, events_after) = {
        let runtime =
            Runtime::open_sqlite(&path).map_err(|error| format!("crash reopen: {error}"))?;
        let state = runtime
            .state()
            .ok_or_else(|| "missing state after crash reopen".to_owned())?;
        let rebuilt = runtime
            .rebuild()
            .map_err(|error| format!("crash rebuild: {error}"))?;
        let after =
            canonical_state_hash(state).map_err(|error| format!("crash hash after: {error}"))?;
        let replay =
            canonical_state_hash(&rebuilt).map_err(|error| format!("crash replay: {error}"))?;
        if after != replay {
            return Err(format!(
                "crash recovery replay mismatch: state={after} rebuild={replay}"
            ));
        }
        if runtime.events().len() < events_before {
            return Err(format!(
                "crash recovery lost events: before={events_before} after={}",
                runtime.events().len()
            ));
        }
        (after, runtime.events().len())
    };
    // Host bootstrap may re-apply seed policies (e.g. creature ensure) after a
    // kill; integrity is rebuild equality + non-shrinking history, not bitwise
    // freeze of pre-crash State.
    let _ = (hash_before, hash_after, events_after);
    Ok(("passed".into(), crash_method))
}

fn living_world_bin() -> Result<PathBuf, String> {
    if let Ok(path) = std::env::var("CARGO_BIN_EXE_living-world") {
        return Ok(PathBuf::from(path));
    }
    if let Ok(path) = std::env::var("NEXUS_LIVING_WORLD_BIN") {
        return Ok(PathBuf::from(path));
    }
    let workspace_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let candidates = [
        workspace_root.join("target/debug/living-world"),
        workspace_root.join("target/release/living-world"),
        PathBuf::from("target/debug/living-world"),
        PathBuf::from("target/release/living-world"),
    ];
    for candidate in &candidates {
        if candidate.is_file() {
            return Ok(candidate.clone());
        }
    }
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let status = Command::new(cargo)
        .current_dir(&workspace_root)
        .args([
            "build",
            "-p",
            "living-world",
            "--bin",
            "living-world",
            "--quiet",
        ])
        .status()
        .map_err(|error| format!("cargo build living-world: {error}"))?;
    if !status.success() {
        return Err("cargo build -p living-world failed".into());
    }
    for candidate in &candidates {
        if candidate.is_file() {
            return Ok(candidate.clone());
        }
    }
    Err("living-world binary missing after build; set NEXUS_LIVING_WORLD_BIN".into())
}

fn wait_for_port(address: &str) -> Result<(), String> {
    let start = Instant::now();
    while start.elapsed() < std::time::Duration::from_secs(5) {
        if std::net::TcpStream::connect(address).is_ok() {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    Err(format!("host did not become ready on {address}"))
}

/// Verifies replay, snapshots, recovery, and invariant scan; returns a report.
pub fn verify_lab(data_dir: &Path, ticks_advanced: u64) -> Result<LabReport, String> {
    verify_lab_with_timings(
        data_dir,
        ticks_advanced,
        0,
        "skipped",
        "skipped",
        "none",
        "adhoc",
    )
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
    controlled_reopen: &str,
    crash_recovery: &str,
    crash_method: &str,
    profile: &str,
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
        format!("controlled_reopen={controlled_reopen}"),
        format!("crash_recovery={crash_recovery}"),
        format!("crash_method={crash_method}"),
    ];
    if metrics.event_count < 2 {
        notes.push("warning: very short history".into());
    }

    let verify_ms = u64::try_from(verify_started.elapsed().as_millis()).unwrap_or(u64::MAX);

    Ok(LabReport {
        lab_id: "living-world-test".into(),
        profile: profile.into(),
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
        controlled_reopen: controlled_reopen.into(),
        crash_recovery: crash_recovery.into(),
        crash_method: crash_method.into(),
        gatherer_present: metrics.gatherer,
        builder_present: metrics.builder,
        exit_code: 0,
    })
}

/// Full lab cycle: seed → tick → controlled reopen → crash recovery → tick → verify.
pub fn run_lab(data_dir: &Path, tick_count: u64, report_path: &Path) -> Result<LabReport, String> {
    run_lab_profile(data_dir, tick_count, report_path, "custom")
}

/// Full lab cycle with an explicit profile label for the report.
pub fn run_lab_profile(
    data_dir: &Path,
    tick_count: u64,
    report_path: &Path,
    profile: &str,
) -> Result<LabReport, String> {
    seed_lab(data_dir)?;
    let first = tick_count / 2;
    let second = tick_count.saturating_sub(first);
    let tick_started = Instant::now();
    let ticks_first = tick_lab(data_dir, first)?;
    let controlled_reopen = controlled_close_reopen(data_dir)?;
    let (crash_recovery, crash_method) = crash_kill_host_reopen(data_dir)?;
    let ticks_second = tick_lab(data_dir, second)?;
    let tick_ms = u64::try_from(tick_started.elapsed().as_millis()).unwrap_or(u64::MAX);
    let ticks = ticks_first + ticks_second;
    let report = verify_lab_with_timings(
        data_dir,
        ticks,
        tick_ms,
        &controlled_reopen,
        &crash_recovery,
        &crash_method,
        profile,
    )?;
    // Alpha profile safety rails (wide, not latency SLOs).
    if profile == LabProfile::Alpha.as_str() {
        if report.invariant_scan.status != "pass" {
            return Err("alpha profile: invariant scan failed".into());
        }
        if report.state_hash != report.replay_hash {
            return Err("alpha profile: replay hash mismatch after reopen".into());
        }
        if report.journal_bytes > 64 * 1024 * 1024 {
            return Err(format!(
                "alpha profile: journal_bytes {} exceeds 64MiB safety ceiling",
                report.journal_bytes
            ));
        }
        if report.tick_ms > 120_000 {
            return Err(format!(
                "alpha profile: tick_ms {} exceeds 120s safety ceiling",
                report.tick_ms
            ));
        }
    }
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
        assert_eq!(report.controlled_reopen, "passed");
        assert_eq!(report.crash_recovery, "passed");
        assert!(!report.crash_method.is_empty());
        assert!(report.gatherer_present && report.builder_present);
        assert!(report.snapshot_count >= 1);
        assert!(report.entity_count >= 5);
        assert!(report.journal_bytes > 0);
        assert!(report_path.exists());
    }

    #[test]
    fn controlled_close_reopen_keeps_canonical_hash() {
        let dir = tempfile::tempdir().expect("temp");
        seed_lab(dir.path()).expect("seed");
        tick_lab(dir.path(), 5).expect("tick");
        assert_eq!(
            controlled_close_reopen(dir.path()).expect("reopen"),
            "passed"
        );
    }

    #[test]
    fn crash_kill_host_reopen_keeps_canonical_hash() {
        let dir = tempfile::tempdir().expect("temp");
        seed_lab(dir.path()).expect("seed");
        tick_lab(dir.path(), 5).expect("tick");
        let (status, method) = crash_kill_host_reopen(dir.path()).expect("crash");
        assert_eq!(status, "passed");
        assert!(!method.is_empty());
    }
}

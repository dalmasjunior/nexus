//! Living World bootstrap and seed policies (ADR-0004 Stage A).

use nexus_domain::CatchUpPolicy;
use nexus_runtime::Runtime;
use tracing::{info, warn};

use crate::agent_controller::AgentRoster;

/// Deterministic report of what bootstrap ensured on this open.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BootstrapReport {
    /// Whether a new World was created (vs reopened).
    pub world_created: bool,
    /// Entity names created during this bootstrap pass.
    pub entities_created: Vec<String>,
    /// Policies ensured this pass.
    pub policies_ensured: Vec<String>,
    /// Pending schedules present after open/catch-up.
    pub schedules_recovered: usize,
    /// Non-fatal warnings.
    pub warnings: Vec<String>,
}

/// Opens or bootstraps the Living World journal and applies seed policies.
pub fn bootstrap_living_world(
    journal_path: &std::path::Path,
    catch_up: CatchUpPolicy,
) -> Result<(Runtime, BootstrapReport, AgentRoster), String> {
    let mut report = BootstrapReport::default();
    let existed = journal_path.exists();
    report.world_created = !existed;

    let mut runtime = Runtime::open_or_bootstrap_sqlite_with_catch_up(
        journal_path,
        "living-world",
        "traveler",
        catch_up,
    )
    .map_err(|error| error.to_string())?;

    ensure_named(&mut runtime, &mut report, "trees", |runtime| {
        runtime.ensure_harvestable_trees(Runtime::forest_tree_target())
    })?;
    ensure_named(
        &mut runtime,
        &mut report,
        "builders_guild",
        Runtime::ensure_builders_guild_policy,
    )?;
    ensure_named(
        &mut runtime,
        &mut report,
        "trader",
        Runtime::ensure_village_trader,
    )?;
    ensure_named(
        &mut runtime,
        &mut report,
        "forest_creature",
        Runtime::ensure_forest_creature,
    )?;
    ensure_named(&mut runtime, &mut report, "gatherer", |runtime| {
        runtime.ensure_named_traveler("gatherer")
    })?;
    ensure_named(&mut runtime, &mut report, "builder", |runtime| {
        runtime.ensure_named_traveler("builder")
    })?;

    report.schedules_recovered = runtime.state().map_or(0, |state| state.schedules.len());
    report.entities_created = present_seed_names(&runtime);

    let roster = roster_from_runtime(&runtime);
    if roster.gatherers.is_empty() {
        report
            .warnings
            .push("gatherer roster empty after bootstrap".into());
    }
    if roster.builders.is_empty() {
        report
            .warnings
            .push("builder roster empty after bootstrap".into());
    }

    log_ready(&runtime, &report);
    Ok((runtime, report, roster))
}

fn ensure_named<F>(
    runtime: &mut Runtime,
    report: &mut BootstrapReport,
    label: &str,
    f: F,
) -> Result<(), String>
where
    F: FnOnce(&mut Runtime) -> nexus_core::NexusResult<()>,
{
    f(runtime).map_err(|error| format!("{label}: {error}"))?;
    report.policies_ensured.push(label.into());
    Ok(())
}

fn present_seed_names(runtime: &Runtime) -> Vec<String> {
    let mut names = Vec::new();
    let Some(state) = runtime.state() else {
        return names;
    };
    for expected in ["trader", "gatherer", "builder", "wolf"] {
        if state
            .entities
            .values()
            .any(|entity| entity.name.eq_ignore_ascii_case(expected))
        {
            names.push(expected.into());
        }
    }
    names.sort();
    names
}

fn roster_from_runtime(runtime: &Runtime) -> AgentRoster {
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

fn log_ready(runtime: &Runtime, report: &BootstrapReport) {
    let Some(state) = runtime.state() else {
        warn!("world missing after bootstrap");
        return;
    };
    let trees = state
        .entities
        .values()
        .filter(|entity| entity.kind == nexus_domain::EntityKind::Tree)
        .count();
    info!(
        world_created = report.world_created,
        trees,
        policies = ?report.policies_ensured,
        "Living World bootstrap ready"
    );
}

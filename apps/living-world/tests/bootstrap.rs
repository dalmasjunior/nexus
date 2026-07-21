//! Living World bootstrap idempotency and report stability.

use std::path::PathBuf;

use living_world::bootstrap_living_world;
use nexus_domain::{CatchUpPolicy, EntityKind};

fn temp_journal(label: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "nexus-bootstrap-{}-{}-{}.sqlite",
        label,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    ));
    path
}

#[test]
fn first_boot_creates_baseline() {
    let path = temp_journal("first");
    let _ = std::fs::remove_file(&path);

    let (runtime, report, roster) =
        bootstrap_living_world(&path, CatchUpPolicy::None).expect("bootstrap");
    assert!(report.world_created);
    assert!(report.policies_ensured.contains(&"trees".into()));
    assert!(report.policies_ensured.contains(&"builders_guild".into()));
    assert!(report.entities_created.contains(&"gatherer".into()));
    assert!(report.entities_created.contains(&"builder".into()));
    assert!(report.entities_created.contains(&"trader".into()));
    assert!(!roster.gatherers.is_empty());
    assert!(!roster.builders.is_empty());

    let state = runtime.state().expect("state");
    let trees = state
        .entities
        .values()
        .filter(|entity| entity.kind == EntityKind::Tree)
        .count();
    assert!(trees >= 2);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn second_boot_does_not_duplicate_seed() {
    let path = temp_journal("second");
    let _ = std::fs::remove_file(&path);

    let (runtime1, report1, _) = bootstrap_living_world(&path, CatchUpPolicy::None).expect("first");
    let entity_count = runtime1.state().expect("state").entities.len();
    let report1_clone = report1.clone();

    drop(runtime1);

    let (runtime2, report2, _) =
        bootstrap_living_world(&path, CatchUpPolicy::None).expect("second");
    assert!(!report2.world_created);
    assert_eq!(report2.entities_created, report1_clone.entities_created);
    assert_eq!(
        runtime2.state().expect("state").entities.len(),
        entity_count
    );
    let wolves = runtime2
        .state()
        .expect("state")
        .entities
        .values()
        .filter(|entity| entity.name.eq_ignore_ascii_case("wolf"))
        .count();
    assert_eq!(wolves, 1);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn bootstrap_report_is_deterministic_for_same_state() {
    let path = temp_journal("report");
    let _ = std::fs::remove_file(&path);

    let (_, first, _) = bootstrap_living_world(&path, CatchUpPolicy::None).expect("a");
    let (_, second, _) = bootstrap_living_world(&path, CatchUpPolicy::None).expect("b");
    assert_eq!(first.entities_created, second.entities_created);
    assert_eq!(first.policies_ensured, second.policies_ensured);
    assert_eq!(first.warnings, second.warnings);
    assert!(!second.world_created);
    let _ = std::fs::remove_file(&path);
}

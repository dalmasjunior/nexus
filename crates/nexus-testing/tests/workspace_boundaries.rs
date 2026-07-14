//! Integration tests for the playable bootstrap and timed World evolution.

use nexus_core::{ActionId, BoundaryId, EntityId, WorldId, WorldTime};
use nexus_domain::{Action, EntityKind, SAPLING_MATURATION_DELAY};
use nexus_runtime::Runtime;
use nexus_testing::{create_world, seeded_runtime};

#[test]
fn world_identity_is_stable_across_duplicate_action() {
    let mut runtime = Runtime::new();
    create_world(&mut runtime, 1, "seed");
    create_world(&mut runtime, 1, "seed");

    assert_eq!(runtime.world_id(), Some(WorldId::new(1)));
    assert_eq!(runtime.events().len(), 1);
    assert_eq!(runtime.world_name(), Some("seed"));
}

#[test]
fn playable_topology_exists() {
    let runtime = seeded_runtime("seed", "traveler");
    let state = runtime.state().expect("state");
    assert!(state.boundary_by_name("village").is_some());
    assert!(state.boundary_by_name("forest").is_some());
    assert!(state.are_connected(BoundaryId::new(1), BoundaryId::new(2)));
    assert!(state.schedules.len() == 1);
}

#[test]
fn entity_identity_is_unique_and_historically_referenceable() {
    let runtime = seeded_runtime("seed", "traveler");
    let entity_id = EntityId::new(1);

    assert!(runtime.state().expect("state").contains_entity(entity_id));
    assert!(runtime.events().iter().any(|event| matches!(
        &event.payload,
        nexus_events::DomainEvent::EntityCreated { entity_id: id, .. } if *id == entity_id
    )));
}

#[test]
fn movement_replay_preserves_location() {
    let mut runtime = seeded_runtime("seed", "traveler");
    let revision = runtime.state().expect("state").revision;
    runtime
        .submit(Action::MoveEntity {
            action_id: ActionId::new(100),
            entity_id: EntityId::new(1),
            to_boundary_id: BoundaryId::new(2),
            expected_revision: revision,
            initiated_by: None,
        })
        .expect("move");

    let rebuilt = runtime.rebuild().expect("rebuild");
    assert_eq!(
        rebuilt.entities[&EntityId::new(1)].boundary_id,
        BoundaryId::new(2)
    );
    assert_eq!(&rebuilt, runtime.state().expect("state"));
}

#[test]
fn nonexistent_entity_movement_is_rejected() {
    let mut runtime = seeded_runtime("seed", "traveler");
    let revision = runtime.state().expect("state").revision;
    let before = runtime.events().len();
    let rejected = runtime
        .submit(Action::MoveEntity {
            action_id: ActionId::new(101),
            entity_id: EntityId::new(99),
            to_boundary_id: BoundaryId::new(2),
            expected_revision: revision,
            initiated_by: None,
        })
        .expect("submit");
    assert!(rejected.is_rejected());
    assert_eq!(runtime.events().len(), before);
}

#[test]
fn world_time_matures_sapling_without_client_actions() {
    let mut runtime = seeded_runtime("seed", "traveler");
    let current = runtime.state().expect("state").clock.time;
    runtime
        .submit(Action::AdvanceTime {
            action_id: ActionId::new(102),
            target: WorldTime::new(current.get() + SAPLING_MATURATION_DELAY),
        })
        .expect("advance");
    let state = runtime.state().expect("state");
    assert_eq!(state.entities[&EntityId::new(2)].kind, EntityKind::Tree);
    assert!(state.schedules.is_empty());
}

#[test]
fn projection_is_printable() {
    let runtime = seeded_runtime("seed", "traveler");
    let projection = runtime.state().expect("state").project_text();
    assert!(projection.contains("World seed"));
    assert!(projection.contains("traveler"));
    assert!(projection.contains("village ↔ forest"));
    assert!(projection.contains("schedules:"));
}

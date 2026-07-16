//! Host-side deterministic Creature Controller (C0/C1).
//!
//! Proposes ordinary Actions with `initiated_by: None`. Never mutates State
//! and never emits Events directly.

use std::collections::{HashMap, HashSet};

use nexus_core::{ActionId, BoundaryId, EntityId, PlayerId, Revision};
use nexus_domain::{Action, EntityKind, WOLF_ATTACK_COOLDOWN};
use nexus_runtime::{ActionResult, Runtime};
use tracing::{debug, info};

/// Ephemeral FSM phase for one Creature (not durable history).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CreaturePhase {
    Idle,
    Chasing,
    Attacking,
    Returning,
}

#[derive(Clone, Debug)]
struct CreatureBrain {
    phase: CreaturePhase,
    target_id: Option<EntityId>,
}

#[derive(Clone, Copy)]
struct CreatureView {
    id: EntityId,
    boundary_id: BoundaryId,
    spawn_boundary: BoundaryId,
    last_attack_at: Option<u64>,
}

/// In-memory Controller State keyed by Creature Entity identity.
#[derive(Default)]
pub struct CreatureController {
    brains: HashMap<EntityId, CreatureBrain>,
}

impl CreatureController {
    /// Runs one Controller decision pass after World Time advances.
    #[allow(clippy::too_many_lines)]
    pub fn step(&mut self, runtime: &mut Runtime, active_players: &HashSet<PlayerId>) {
        let Some(snapshot) = runtime.state().map(|state| {
            let creatures: Vec<CreatureView> = state
                .entities
                .values()
                .filter(|entity| entity.kind == EntityKind::Creature)
                .map(|entity| {
                    let record = state.creature_records.get(&entity.id);
                    CreatureView {
                        id: entity.id,
                        boundary_id: entity.boundary_id,
                        spawn_boundary: record
                            .map_or(entity.boundary_id, |creature| creature.spawn_boundary_id),
                        last_attack_at: record.and_then(|creature| {
                            creature.last_attack_at.map(nexus_core::WorldTime::get)
                        }),
                    }
                })
                .collect();
            let online_targets: Vec<(EntityId, BoundaryId)> = state
                .controls
                .values()
                .filter(|grant| active_players.contains(&grant.player_id))
                .filter_map(|grant| {
                    let entity = state.entities.get(&grant.entity_id)?;
                    (entity.kind == EntityKind::Traveler).then_some((entity.id, entity.boundary_id))
                })
                .collect();
            let connections: Vec<(BoundaryId, BoundaryId)> = state
                .connections
                .iter()
                .map(|connection| (connection.a, connection.b))
                .collect();
            (
                creatures,
                online_targets,
                connections,
                state.revision,
                state.clock.time.get(),
                !active_players.is_empty(),
            )
        }) else {
            return;
        };
        let (creatures, online_targets, connections, revision, now, any_online) = snapshot;

        if creatures.is_empty() {
            self.brains.clear();
            return;
        }

        self.brains
            .retain(|id, _| creatures.iter().any(|creature| creature.id == *id));

        for creature in creatures {
            let brain = self.brains.entry(creature.id).or_insert(CreatureBrain {
                phase: CreaturePhase::Idle,
                target_id: None,
            });

            if !any_online && brain.phase == CreaturePhase::Idle {
                continue;
            }

            if let Some(target_id) = brain.target_id {
                let still_valid = online_targets.iter().any(|(id, _)| *id == target_id);
                if !still_valid {
                    brain.target_id = None;
                    if brain.phase != CreaturePhase::Idle {
                        brain.phase = CreaturePhase::Returning;
                    }
                }
            }

            // Acquire: prefer same-Boundary targets, else connected (pursuit).
            if brain.phase == CreaturePhase::Idle && brain.target_id.is_none() {
                if let Some((target_id, target_boundary)) =
                    select_target(creature.boundary_id, &online_targets, &connections)
                {
                    brain.target_id = Some(target_id);
                    brain.phase = if target_boundary == creature.boundary_id {
                        CreaturePhase::Attacking
                    } else {
                        CreaturePhase::Chasing
                    };
                    info!(
                        creature = creature.id.get(),
                        target = target_id.get(),
                        ?brain.phase,
                        "creature acquired target"
                    );
                }
            }

            match brain.phase {
                CreaturePhase::Idle => {}
                CreaturePhase::Chasing => {
                    let Some(target_id) = brain.target_id else {
                        brain.phase = CreaturePhase::Returning;
                        continue;
                    };
                    let Some((_, target_boundary)) =
                        online_targets.iter().find(|(id, _)| *id == target_id)
                    else {
                        brain.phase = CreaturePhase::Returning;
                        brain.target_id = None;
                        continue;
                    };
                    if *target_boundary == creature.boundary_id {
                        brain.phase = CreaturePhase::Attacking;
                        try_attack(runtime, creature, target_id, now);
                    } else {
                        let moved = submit_move(runtime, creature.id, *target_boundary, revision);
                        if !moved {
                            debug!(
                                creature = creature.id.get(),
                                "creature chase move not accepted"
                            );
                        }
                    }
                }
                CreaturePhase::Attacking => {
                    let Some(target_id) = brain.target_id else {
                        brain.phase = CreaturePhase::Returning;
                        continue;
                    };
                    let Some((_, target_boundary)) =
                        online_targets.iter().find(|(id, _)| *id == target_id)
                    else {
                        brain.phase = CreaturePhase::Returning;
                        brain.target_id = None;
                        continue;
                    };
                    if *target_boundary != creature.boundary_id {
                        brain.phase = CreaturePhase::Chasing;
                        continue;
                    }
                    try_attack(runtime, creature, target_id, now);
                }
                CreaturePhase::Returning => {
                    if creature.boundary_id == creature.spawn_boundary {
                        brain.phase = CreaturePhase::Idle;
                        brain.target_id = None;
                        continue;
                    }
                    if submit_move(runtime, creature.id, creature.spawn_boundary, revision) {
                        brain.phase = CreaturePhase::Idle;
                        brain.target_id = None;
                    }
                }
            }
        }
    }
}

fn select_target(
    creature_boundary: BoundaryId,
    online_targets: &[(EntityId, BoundaryId)],
    connections: &[(BoundaryId, BoundaryId)],
) -> Option<(EntityId, BoundaryId)> {
    if let Some(target) = online_targets
        .iter()
        .copied()
        .find(|(_, boundary)| *boundary == creature_boundary)
    {
        return Some(target);
    }
    online_targets.iter().copied().find(|(_, boundary)| {
        connections.iter().any(|(a, b)| {
            (*a == creature_boundary && *b == *boundary)
                || (*b == creature_boundary && *a == *boundary)
        })
    })
}

fn try_attack(runtime: &mut Runtime, creature: CreatureView, target_id: EntityId, now: u64) {
    let cooling = creature
        .last_attack_at
        .is_some_and(|last| now.saturating_sub(last) < WOLF_ATTACK_COOLDOWN);
    if cooling {
        return;
    }
    let action_id = runtime.next_action_id();
    match runtime.submit(Action::Attack {
        action_id,
        attacker_id: creature.id,
        target_id,
        initiated_by: None,
    }) {
        Ok(ActionResult::Accepted(_)) => {
            info!(
                creature = creature.id.get(),
                target = target_id.get(),
                "creature attack accepted"
            );
        }
        Ok(ActionResult::Rejected { reason }) => {
            info!(
                creature = creature.id.get(),
                target = target_id.get(),
                %reason,
                "creature attack rejected"
            );
        }
        Ok(ActionResult::Duplicate(_)) => {}
        Err(error) => {
            info!(creature = creature.id.get(), %error, "creature attack failed");
        }
    }
}

fn submit_move(
    runtime: &mut Runtime,
    entity_id: EntityId,
    to_boundary_id: BoundaryId,
    expected_revision: Revision,
) -> bool {
    let action_id: ActionId = runtime.next_action_id();
    matches!(
        runtime.submit(Action::MoveEntity {
            action_id,
            entity_id,
            to_boundary_id,
            expected_revision,
            initiated_by: None,
        }),
        Ok(ActionResult::Accepted(_))
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_core::{AccountId, BoundaryId, EntityId};
    use nexus_domain::Action;
    use nexus_runtime::Runtime;

    #[test]
    fn controller_attacks_online_traveler_in_same_boundary() {
        let mut runtime = Runtime::bootstrap_playable("ctrl", "traveler").expect("boot");
        runtime.ensure_forest_creature().expect("wolf");

        let create_player = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::CreatePlayer {
                    action_id: create_player,
                    account_id: AccountId::new(1),
                    display_name: "hunter".into(),
                })
                .expect("player")
                .is_accepted()
        );
        let player_id = *runtime
            .state()
            .expect("state")
            .players
            .keys()
            .next()
            .expect("player");
        let grant = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::GrantEntityControl {
                    action_id: grant,
                    player_id,
                    entity_id: EntityId::new(1),
                })
                .expect("grant")
                .is_accepted()
        );

        let revision = runtime.state().expect("state").revision;
        let move_id = runtime.next_action_id();
        assert!(
            runtime
                .submit(Action::MoveEntity {
                    action_id: move_id,
                    entity_id: EntityId::new(1),
                    to_boundary_id: BoundaryId::new(2),
                    expected_revision: revision,
                    initiated_by: None,
                })
                .expect("move")
                .is_accepted()
        );

        let mut active = HashSet::new();
        active.insert(player_id);
        let mut controller = CreatureController::default();
        controller.step(&mut runtime, &active);

        assert!(
            runtime
                .events()
                .iter()
                .any(|event| event.type_name() == "combat.attack_resolved"),
            "controller should attack on the acquisition tick"
        );
        assert!(
            runtime
                .state()
                .expect("state")
                .health
                .get(&EntityId::new(1))
                .copied()
                .unwrap_or(5)
                < 5,
            "traveler should have taken damage"
        );
    }
}

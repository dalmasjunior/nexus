//! ClientAction adaptation to domain Actions with idempotency.

use std::sync::Mutex;

use nexus_core::{EntityId, ObserverId, PlayerId, Revision};
use nexus_domain::{Action, EntityKind};
use nexus_protocol::{ActionOutcome, ClientAction};
use nexus_runtime::{ActionResult, PendingClientAction};
use sha2::{Digest, Sha256};

use crate::host::{WorldHost, lock_host};
use crate::projection::stored_to_wire;
use crate::session::controlled_entity;

pub(crate) fn submit_move(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
    payload_hash: [u8; 32],
    to_boundary: &str,
    expected_revision: u64,
) -> ActionOutcome {
    let mut host = lock_host(host);
    if let Some(outcome) =
        lookup_client_outcome(&mut host, player_id, client_action_id, &payload_hash)
    {
        return outcome;
    }

    let (entity_id, to_boundary_id) = {
        let Some(state) = host.runtime.state() else {
            return ActionOutcome::Rejected {
                reason: "world does not exist".into(),
            };
        };
        let Some(entity_id) = controlled_entity(state, player_id) else {
            return ActionOutcome::Rejected {
                reason: "player does not control entity".into(),
            };
        };
        let Some(boundary) = state.boundary_by_name(to_boundary) else {
            return ActionOutcome::Rejected {
                reason: "destination boundary does not exist".into(),
            };
        };
        (entity_id, boundary.id)
    };

    let action = Action::MoveEntity {
        action_id: host.runtime.next_action_id(),
        entity_id,
        to_boundary_id,
        expected_revision: Revision::new(expected_revision),
        initiated_by: Some(player_id),
    };

    submit_client_action(
        &mut host,
        observer_id,
        player_id,
        client_action_id,
        payload_hash,
        action,
    )
}

pub(crate) fn submit_harvest_tree(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
    payload_hash: [u8; 32],
    requested_tree_id: Option<u64>,
) -> ActionOutcome {
    let mut host = lock_host(host);
    if let Some(outcome) =
        lookup_client_outcome(&mut host, player_id, client_action_id, &payload_hash)
    {
        return outcome;
    }
    let Some(state) = host.runtime.state() else {
        return ActionOutcome::Rejected {
            reason: "world does not exist".into(),
        };
    };
    let Some(harvester_id) = controlled_entity(state, player_id) else {
        return ActionOutcome::Rejected {
            reason: "player does not control entity".into(),
        };
    };
    let Some(harvester) = state.entities.get(&harvester_id) else {
        return ActionOutcome::Rejected {
            reason: "harvester does not exist".into(),
        };
    };
    let boundary = harvester.boundary_id;
    let trees: Vec<_> = state
        .entities
        .values()
        .filter(|entity| entity.kind == EntityKind::Tree && entity.boundary_id == boundary)
        .map(|entity| entity.id)
        .collect();
    let tree_id = if let Some(raw) = requested_tree_id {
        let id = EntityId::new(raw);
        if !trees.contains(&id) {
            return ActionOutcome::Rejected {
                reason: "tree not in current boundary".into(),
            };
        }
        id
    } else if trees.len() == 1 {
        trees[0]
    } else if trees.is_empty() {
        return ActionOutcome::Rejected {
            reason: "no tree in current boundary".into(),
        };
    } else {
        return ActionOutcome::Rejected {
            reason: "multiple trees here; use harvest <tree_id>".into(),
        };
    };
    let action = Action::HarvestTree {
        action_id: host.runtime.next_action_id(),
        tree_id,
        harvester_id,
        initiated_by: Some(player_id),
    };
    submit_client_action(
        &mut host,
        observer_id,
        player_id,
        client_action_id,
        payload_hash,
        action,
    )
}

pub(crate) fn submit_cancel_harvest(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
    payload_hash: [u8; 32],
) -> ActionOutcome {
    let mut host = lock_host(host);
    if let Some(outcome) =
        lookup_client_outcome(&mut host, player_id, client_action_id, &payload_hash)
    {
        return outcome;
    }
    let Some(state) = host.runtime.state() else {
        return ActionOutcome::Rejected {
            reason: "world does not exist".into(),
        };
    };
    let Some(harvester_id) = controlled_entity(state, player_id) else {
        return ActionOutcome::Rejected {
            reason: "player does not control entity".into(),
        };
    };
    let Some(harvester) = state.entities.get(&harvester_id) else {
        return ActionOutcome::Rejected {
            reason: "harvester does not exist".into(),
        };
    };
    let boundary = harvester.boundary_id;
    let Some(process_id) = state
        .entities
        .values()
        .find(|entity| entity.kind == EntityKind::HarvestProcess && entity.boundary_id == boundary)
        .map(|entity| entity.id)
    else {
        return ActionOutcome::Rejected {
            reason: "process does not exist".into(),
        };
    };
    let action = Action::CancelHarvestProcess {
        action_id: host.runtime.next_action_id(),
        process_id,
        initiated_by: Some(player_id),
    };
    submit_client_action(
        &mut host,
        observer_id,
        player_id,
        client_action_id,
        payload_hash,
        action,
    )
}

pub(crate) fn submit_learn_recipe(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
    payload_hash: [u8; 32],
) -> ActionOutcome {
    let mut host = lock_host(host);
    if let Some(outcome) =
        lookup_client_outcome(&mut host, player_id, client_action_id, &payload_hash)
    {
        return outcome;
    }
    let Some(state) = host.runtime.state() else {
        return ActionOutcome::Rejected {
            reason: "world does not exist".into(),
        };
    };
    let Some(entity_id) = controlled_entity(state, player_id) else {
        return ActionOutcome::Rejected {
            reason: "player does not control entity".into(),
        };
    };
    let action = Action::LearnShelterRecipe {
        action_id: host.runtime.next_action_id(),
        entity_id,
        initiated_by: Some(player_id),
    };
    submit_client_action(
        &mut host,
        observer_id,
        player_id,
        client_action_id,
        payload_hash,
        action,
    )
}

pub(crate) fn submit_start_build(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
    payload_hash: [u8; 32],
) -> ActionOutcome {
    let mut host = lock_host(host);
    if let Some(outcome) =
        lookup_client_outcome(&mut host, player_id, client_action_id, &payload_hash)
    {
        return outcome;
    }
    let Some(state) = host.runtime.state() else {
        return ActionOutcome::Rejected {
            reason: "world does not exist".into(),
        };
    };
    let Some(builder_id) = controlled_entity(state, player_id) else {
        return ActionOutcome::Rejected {
            reason: "player does not control entity".into(),
        };
    };
    let Some(wood_batch_id) = state.batches_held_by(builder_id).into_iter().next() else {
        return ActionOutcome::Rejected {
            reason: "builder does not hold wood batch".into(),
        };
    };
    let action = Action::StartBuildShelter {
        action_id: host.runtime.next_action_id(),
        builder_id,
        wood_batch_id,
        initiated_by: Some(player_id),
    };
    submit_client_action(
        &mut host,
        observer_id,
        player_id,
        client_action_id,
        payload_hash,
        action,
    )
}

pub(crate) fn submit_cancel_craft(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
    payload_hash: [u8; 32],
) -> ActionOutcome {
    let mut host = lock_host(host);
    if let Some(outcome) =
        lookup_client_outcome(&mut host, player_id, client_action_id, &payload_hash)
    {
        return outcome;
    }
    let Some(state) = host.runtime.state() else {
        return ActionOutcome::Rejected {
            reason: "world does not exist".into(),
        };
    };
    let Some(builder_id) = controlled_entity(state, player_id) else {
        return ActionOutcome::Rejected {
            reason: "player does not control entity".into(),
        };
    };
    let Some(builder) = state.entities.get(&builder_id) else {
        return ActionOutcome::Rejected {
            reason: "builder does not exist".into(),
        };
    };
    let builder_boundary = builder.boundary_id;
    let Some(process_id) = state
        .entities
        .values()
        .find(|entity| {
            entity.kind == EntityKind::CraftingProcess && entity.boundary_id == builder_boundary
        })
        .map(|entity| entity.id)
    else {
        return ActionOutcome::Rejected {
            reason: "process does not exist".into(),
        };
    };
    let action = Action::CancelCraftingProcess {
        action_id: host.runtime.next_action_id(),
        process_id,
        initiated_by: Some(player_id),
    };
    submit_client_action(
        &mut host,
        observer_id,
        player_id,
        client_action_id,
        payload_hash,
        action,
    )
}

pub(crate) fn submit_teach(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
    payload_hash: [u8; 32],
    learner_id: u64,
) -> ActionOutcome {
    let mut host = lock_host(host);
    if let Some(outcome) =
        lookup_client_outcome(&mut host, player_id, client_action_id, &payload_hash)
    {
        return outcome;
    }
    let Some(state) = host.runtime.state() else {
        return ActionOutcome::Rejected {
            reason: "world does not exist".into(),
        };
    };
    let Some(teacher_id) = controlled_entity(state, player_id) else {
        return ActionOutcome::Rejected {
            reason: "player does not control entity".into(),
        };
    };
    let action = Action::TeachShelterRecipe {
        action_id: host.runtime.next_action_id(),
        teacher_id,
        learner_id: EntityId::new(learner_id),
        initiated_by: Some(player_id),
    };
    submit_client_action(
        &mut host,
        observer_id,
        player_id,
        client_action_id,
        payload_hash,
        action,
    )
}

pub(crate) fn submit_observe(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
    payload_hash: [u8; 32],
) -> ActionOutcome {
    let mut host = lock_host(host);
    if let Some(outcome) =
        lookup_client_outcome(&mut host, player_id, client_action_id, &payload_hash)
    {
        return outcome;
    }
    let Some(state) = host.runtime.state() else {
        return ActionOutcome::Rejected {
            reason: "world does not exist".into(),
        };
    };
    let Some(entity_id) = controlled_entity(state, player_id) else {
        return ActionOutcome::Rejected {
            reason: "player does not control entity".into(),
        };
    };
    let Some(body) = state.entities.get(&entity_id) else {
        return ActionOutcome::Rejected {
            reason: "entity does not exist".into(),
        };
    };
    let boundary = body.boundary_id;
    let Some(process_id) = state
        .entities
        .values()
        .find(|entity| entity.kind == EntityKind::CraftingProcess && entity.boundary_id == boundary)
        .map(|entity| entity.id)
    else {
        return ActionOutcome::Rejected {
            reason: "process does not exist".into(),
        };
    };
    let action = Action::ObserveShelterBuild {
        action_id: host.runtime.next_action_id(),
        observer_id: entity_id,
        process_id,
        initiated_by: Some(player_id),
    };
    submit_client_action(
        &mut host,
        observer_id,
        player_id,
        client_action_id,
        payload_hash,
        action,
    )
}

pub(crate) fn submit_create_offer(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
    payload_hash: [u8; 32],
) -> ActionOutcome {
    let mut host = lock_host(host);
    if let Some(outcome) =
        lookup_client_outcome(&mut host, player_id, client_action_id, &payload_hash)
    {
        return outcome;
    }
    let Some(state) = host.runtime.state() else {
        return ActionOutcome::Rejected {
            reason: "world does not exist".into(),
        };
    };
    let Some(offerer_id) = controlled_entity(state, player_id) else {
        return ActionOutcome::Rejected {
            reason: "player does not control entity".into(),
        };
    };
    let Some(offered_batch_id) = state.batches_held_by(offerer_id).into_iter().next() else {
        return ActionOutcome::Rejected {
            reason: "offerer does not hold wood batch".into(),
        };
    };
    let action = Action::CreateBarterOffer {
        action_id: host.runtime.next_action_id(),
        offerer_id,
        offered_batch_id,
        initiated_by: Some(player_id),
    };
    submit_client_action(
        &mut host,
        observer_id,
        player_id,
        client_action_id,
        payload_hash,
        action,
    )
}

pub(crate) fn submit_accept_offer(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
    payload_hash: [u8; 32],
    offer_id: u64,
    deferred: bool,
) -> ActionOutcome {
    let mut host = lock_host(host);
    if let Some(outcome) =
        lookup_client_outcome(&mut host, player_id, client_action_id, &payload_hash)
    {
        return outcome;
    }
    let Some(state) = host.runtime.state() else {
        return ActionOutcome::Rejected {
            reason: "world does not exist".into(),
        };
    };
    let Some(acceptor_id) = controlled_entity(state, player_id) else {
        return ActionOutcome::Rejected {
            reason: "player does not control entity".into(),
        };
    };
    let Some(payment_batch_id) = state.batches_held_by(acceptor_id).into_iter().next() else {
        return ActionOutcome::Rejected {
            reason: "acceptor does not hold wood batch".into(),
        };
    };
    let action = Action::AcceptOffer {
        action_id: host.runtime.next_action_id(),
        offer_id: EntityId::new(offer_id),
        acceptor_id,
        payment_batch_id,
        deferred,
        initiated_by: Some(player_id),
    };
    submit_client_action(
        &mut host,
        observer_id,
        player_id,
        client_action_id,
        payload_hash,
        action,
    )
}

pub(crate) fn submit_cancel_offer(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
    payload_hash: [u8; 32],
    offer_id: u64,
) -> ActionOutcome {
    let mut host = lock_host(host);
    if let Some(outcome) =
        lookup_client_outcome(&mut host, player_id, client_action_id, &payload_hash)
    {
        return outcome;
    }
    let action = Action::CancelOffer {
        action_id: host.runtime.next_action_id(),
        offer_id: EntityId::new(offer_id),
        initiated_by: Some(player_id),
    };
    submit_client_action(
        &mut host,
        observer_id,
        player_id,
        client_action_id,
        payload_hash,
        action,
    )
}

pub(crate) fn submit_repay_debt(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
    payload_hash: [u8; 32],
    debt_id: u64,
) -> ActionOutcome {
    let mut host = lock_host(host);
    if let Some(outcome) =
        lookup_client_outcome(&mut host, player_id, client_action_id, &payload_hash)
    {
        return outcome;
    }
    let Some(state) = host.runtime.state() else {
        return ActionOutcome::Rejected {
            reason: "world does not exist".into(),
        };
    };
    let Some(debtor_entity) = controlled_entity(state, player_id) else {
        return ActionOutcome::Rejected {
            reason: "player does not control entity".into(),
        };
    };
    let action = Action::RepayDebt {
        action_id: host.runtime.next_action_id(),
        debt_id: EntityId::new(debt_id),
        payer_id: debtor_entity,
        initiated_by: Some(player_id),
    };
    submit_client_action(
        &mut host,
        observer_id,
        player_id,
        client_action_id,
        payload_hash,
        action,
    )
}

pub(crate) fn submit_attack(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
    payload_hash: [u8; 32],
    target_id: u64,
) -> ActionOutcome {
    let mut host = lock_host(host);
    if let Some(outcome) =
        lookup_client_outcome(&mut host, player_id, client_action_id, &payload_hash)
    {
        return outcome;
    }
    let Some(state) = host.runtime.state() else {
        return ActionOutcome::Rejected {
            reason: "world does not exist".into(),
        };
    };
    let Some(attacker_id) = controlled_entity(state, player_id) else {
        return ActionOutcome::Rejected {
            reason: "player does not control entity".into(),
        };
    };
    let action = Action::Attack {
        action_id: host.runtime.next_action_id(),
        attacker_id,
        target_id: EntityId::new(target_id),
        initiated_by: Some(player_id),
    };
    submit_client_action(
        &mut host,
        observer_id,
        player_id,
        client_action_id,
        payload_hash,
        action,
    )
}

pub(crate) fn submit_revoke_control(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
    payload_hash: [u8; 32],
) -> ActionOutcome {
    let mut host = lock_host(host);
    if let Some(outcome) =
        lookup_client_outcome(&mut host, player_id, client_action_id, &payload_hash)
    {
        return outcome;
    }

    let Some(state) = host.runtime.state() else {
        return ActionOutcome::Rejected {
            reason: "world does not exist".into(),
        };
    };
    let Some(entity_id) = state.entities_controlled_by(player_id).into_iter().next() else {
        return ActionOutcome::Rejected {
            reason: "control grant does not exist".into(),
        };
    };

    let action = Action::RevokeEntityControl {
        action_id: host.runtime.next_action_id(),
        player_id,
        entity_id,
    };
    submit_client_action(
        &mut host,
        observer_id,
        player_id,
        client_action_id,
        payload_hash,
        action,
    )
}

pub(crate) fn submit_action(host: &mut WorldHost, action: Action) -> ActionOutcome {
    match host.runtime.submit(action) {
        Ok(ActionResult::Accepted(_)) => ActionOutcome::Accepted,
        Ok(ActionResult::Duplicate(_)) => ActionOutcome::Duplicate,
        Ok(ActionResult::Rejected { reason }) => ActionOutcome::Rejected { reason },
        Err(error) => ActionOutcome::Rejected {
            reason: error.to_string(),
        },
    }
}

pub(crate) fn lookup_client_outcome(
    host: &mut WorldHost,
    player_id: PlayerId,
    client_action_id: u64,
    payload_hash: &[u8; 32],
) -> Option<ActionOutcome> {
    let Ok(Some((stored_hash, existing))) = host
        .runtime
        .client_action_outcome(player_id, client_action_id)
    else {
        return None;
    };
    if stored_hash.as_slice() != payload_hash.as_slice() {
        return Some(ActionOutcome::Rejected {
            reason: "idempotency_key_reused_with_different_payload".into(),
        });
    }
    Some(stored_to_wire(existing))
}

pub(crate) fn submit_client_action(
    host: &mut WorldHost,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
    payload_hash: [u8; 32],
    action: Action,
) -> ActionOutcome {
    host.runtime.begin_client_action(PendingClientAction {
        player_id,
        client_action_id,
        observer_id,
        payload_hash,
    });
    submit_action(host, action)
}

pub(crate) fn hash_client_action(action: &ClientAction) -> [u8; 32] {
    let encoded = serde_json::to_vec(action).unwrap_or_default();
    let digest = Sha256::digest(encoded);
    let mut out = [0_u8; 32];
    out.copy_from_slice(&digest);
    out
}

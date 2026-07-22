//! Deterministic Agent Controllers (Horizon IV / M13–M17).
//!
//! Proposes ordinary Actions with `initiated_by: None`. Never mutates State
//! and never emits Events directly. Skips an Entity when a connected Player
//! holds control of that body (human takeover).

use std::collections::HashSet;

use nexus_core::{ActionId, BoundaryId, EntityId, PlayerId, Revision};
use nexus_domain::{Action, EntityKind, RECIPE_SHELTER_V1, ReputationStance, ScheduleKind};
use tracing::{debug, info, warn};

use nexus_runtime::{ActionResult, Runtime};

const GUILD_RECORD_LABEL: &str = "guild_record";
/// Explicit Entity bindings for deterministic Controllers (ADR-0004).
#[derive(Clone, Debug, Default)]
pub struct AgentRoster {
    /// Gatherer Entity identities.
    pub gatherers: Vec<EntityId>,
    /// Builder Entity identities.
    pub builders: Vec<EntityId>,
}

/// Ephemeral gatherer FSM (not durable history).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum GathererPhase {
    #[default]
    SeekWood,
    WaitHarvest,
    OfferWood,
}

/// Ephemeral builder social FSM (not durable history).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum BuilderPhase {
    #[default]
    Learn,
    SeekWood,
    WaitHarvest,
    Trade,
    Build,
    WaitBuild,
    Remember,
    Teach,
    Idle,
}

#[derive(Clone, Debug, Default)]
struct GathererBrain {
    phase: GathererPhase,
}

#[derive(Clone, Debug, Default)]
#[allow(clippy::struct_excessive_bools)]
struct BuilderBrain {
    phase: BuilderPhase,
    /// Waiting for an open deferred Debt to default (do not repay).
    waiting_for_default: bool,
    /// After a debt default, next trade tries deferred once (expect reject).
    try_deferred_fail: bool,
    /// Deferred accept was rejected under Negative stance.
    deferred_fail_seen: bool,
    noted: bool,
}

/// In-memory Agent Controllers for Horizon IV autonomy.
#[derive(Default)]
pub struct AgentController {
    roster: AgentRoster,
    gatherer: GathererBrain,
    builder: BuilderBrain,
}

impl AgentController {
    /// Builds a Controller with an explicit Entity roster.
    #[must_use]
    pub fn with_roster(roster: AgentRoster) -> Self {
        Self {
            roster,
            ..Self::default()
        }
    }

    /// Runs one Controller decision pass after World Time advances.
    pub fn step(&mut self, runtime: &mut Runtime, active_players: &HashSet<PlayerId>) {
        let gatherer_id = self.roster.gatherers.first().copied();
        let builder_id = self.roster.builders.first().copied();
        let Some(world_view) = snapshot(runtime, active_players, gatherer_id, builder_id) else {
            return;
        };

        if let Some(gatherer_id) = world_view.gatherer_id {
            if world_view.human_controlled.contains(&gatherer_id) {
                debug!(
                    entity = gatherer_id.get(),
                    "gatherer skipped (human takeover)"
                );
            } else {
                step_gatherer(runtime, &mut self.gatherer, gatherer_id, &world_view);
            }
        }

        let Some(world_view) = snapshot(runtime, active_players, gatherer_id, builder_id) else {
            return;
        };
        if let Some(builder_id) = world_view.builder_id {
            if world_view.human_controlled.contains(&builder_id) {
                debug!(
                    entity = builder_id.get(),
                    "builder skipped (human takeover)"
                );
            } else {
                step_builder(runtime, &mut self.builder, builder_id, &world_view);
            }
        }
    }
}

#[derive(Clone, Debug)]
#[allow(clippy::struct_excessive_bools)]
struct WorldView {
    revision: Revision,
    village_id: BoundaryId,
    forest_id: BoundaryId,
    gatherer_id: Option<EntityId>,
    builder_id: Option<EntityId>,
    gatherer_boundary: Option<BoundaryId>,
    builder_boundary: Option<BoundaryId>,
    gatherer_wood: Vec<EntityId>,
    builder_wood: Vec<EntityId>,
    gatherer_busy: bool,
    builder_busy: bool,
    builder_knows: bool,
    gatherer_knows: bool,
    tree_id: Option<EntityId>,
    open_offer: Option<(EntityId, EntityId)>,
    builder_debt: Option<EntityId>,
    builder_owed_batch: Option<EntityId>,
    builder_stance: ReputationStance,
    has_guild_note: bool,
    human_controlled: HashSet<EntityId>,
}

fn snapshot(
    runtime: &Runtime,
    active_players: &HashSet<PlayerId>,
    gatherer_id: Option<EntityId>,
    builder_id: Option<EntityId>,
) -> Option<WorldView> {
    let state = runtime.state()?;
    let village_id = state.boundary_by_name("village")?.id;
    let forest_id = state.boundary_by_name("forest")?.id;
    let gatherer_boundary =
        gatherer_id.and_then(|id| state.entities.get(&id).map(|e| e.boundary_id));
    let builder_boundary = builder_id.and_then(|id| state.entities.get(&id).map(|e| e.boundary_id));
    let gatherer_wood = gatherer_id.map_or_else(Vec::new, |id| state.batches_held_by(id));
    let builder_wood = builder_id.map_or_else(Vec::new, |id| state.batches_held_by(id));
    let gatherer_busy = gatherer_id.is_some_and(|id| entity_has_process(state, id));
    let builder_busy = builder_id.is_some_and(|id| entity_has_process(state, id));
    let builder_knows = builder_id.is_some_and(|id| state.knows_recipe(id, RECIPE_SHELTER_V1));
    let gatherer_knows = gatherer_id.is_some_and(|id| state.knows_recipe(id, RECIPE_SHELTER_V1));
    let tree_id = state
        .entities
        .values()
        .find(|entity| entity.kind == EntityKind::Tree)
        .map(|entity| entity.id);
    let open_offer = state
        .market_offers
        .iter()
        .next()
        .map(|(offer_id, offer)| (*offer_id, offer.offerer_id));
    let builder_debt = builder_id.and_then(|id| {
        state
            .debts
            .iter()
            .find(|(_, debt)| debt.debtor_id == id)
            .map(|(debt_id, _)| *debt_id)
    });
    let builder_owed_batch = builder_id.and_then(|id| {
        state
            .debts
            .values()
            .find(|debt| debt.debtor_id == id)
            .map(|debt| debt.owed_batch_id)
    });
    let builder_stance = builder_id.map_or(ReputationStance::Unknown, |id| {
        runtime
            .project_reputation("builders_guild", id)
            .map_or(ReputationStance::Unknown, |projection| projection.stance)
    });
    let has_guild_note = state
        .private_reputation_notes
        .iter()
        .any(|note| note.label == GUILD_RECORD_LABEL);
    let human_controlled = state
        .controls
        .values()
        .filter(|grant| active_players.contains(&grant.player_id))
        .map(|grant| grant.entity_id)
        .collect();
    Some(WorldView {
        revision: state.revision,
        village_id,
        forest_id,
        gatherer_id,
        builder_id,
        gatherer_boundary,
        builder_boundary,
        gatherer_wood,
        builder_wood,
        gatherer_busy,
        builder_busy,
        builder_knows,
        gatherer_knows,
        tree_id,
        open_offer,
        builder_debt,
        builder_owed_batch,
        builder_stance,
        has_guild_note,
        human_controlled,
    })
}

fn entity_has_process(state: &nexus_domain::WorldState, entity_id: EntityId) -> bool {
    state
        .schedules
        .values()
        .any(|schedule| match &schedule.kind {
            ScheduleKind::CompleteHarvest { harvester_id, .. } => *harvester_id == entity_id,
            ScheduleKind::CompleteCraftingProcess { initiator_id, .. } => {
                *initiator_id == entity_id
            }
            _ => false,
        })
}

fn pick_build_wood(view: &WorldView) -> Option<EntityId> {
    view.builder_wood
        .iter()
        .copied()
        .find(|batch_id| view.builder_owed_batch != Some(*batch_id))
        .or_else(|| view.builder_wood.first().copied())
}

fn step_gatherer(
    runtime: &mut Runtime,
    brain: &mut GathererBrain,
    gatherer_id: EntityId,
    view: &WorldView,
) {
    if view.gatherer_busy {
        brain.phase = GathererPhase::WaitHarvest;
        return;
    }

    let Some(boundary) = view.gatherer_boundary else {
        return;
    };
    let has_wood = !view.gatherer_wood.is_empty();
    let has_own_offer = view
        .open_offer
        .is_some_and(|(_, offerer)| offerer == gatherer_id);

    match brain.phase {
        GathererPhase::WaitHarvest => {
            brain.phase = if has_wood {
                GathererPhase::OfferWood
            } else {
                GathererPhase::SeekWood
            };
        }
        GathererPhase::SeekWood => {
            if has_wood {
                brain.phase = GathererPhase::OfferWood;
                return;
            }
            if boundary != view.forest_id {
                submit_move(runtime, gatherer_id, view.forest_id, view.revision);
                return;
            }
            if let Some(tree_id) = view.tree_id {
                if submit_harvest(runtime, gatherer_id, tree_id) {
                    brain.phase = GathererPhase::WaitHarvest;
                }
            }
        }
        GathererPhase::OfferWood => {
            if has_own_offer {
                return;
            }
            if !has_wood {
                brain.phase = GathererPhase::SeekWood;
                return;
            }
            if boundary != view.village_id {
                submit_move(runtime, gatherer_id, view.village_id, view.revision);
                return;
            }
            if let Some(batch_id) = view.gatherer_wood.first().copied() {
                submit_offer(runtime, gatherer_id, batch_id);
            }
        }
    }
}

#[allow(clippy::too_many_lines)]
fn step_builder(
    runtime: &mut Runtime,
    brain: &mut BuilderBrain,
    builder_id: EntityId,
    view: &WorldView,
) {
    if view.builder_busy {
        if brain.phase == BuilderPhase::Build {
            brain.phase = BuilderPhase::WaitBuild;
        } else if brain.phase == BuilderPhase::SeekWood {
            brain.phase = BuilderPhase::WaitHarvest;
        }
        return;
    }

    let Some(boundary) = view.builder_boundary else {
        return;
    };

    match brain.phase {
        BuilderPhase::Learn => {
            if view.builder_knows {
                brain.phase = BuilderPhase::SeekWood;
                return;
            }
            submit_learn(runtime, builder_id);
            brain.phase = BuilderPhase::SeekWood;
        }
        BuilderPhase::WaitHarvest => {
            brain.phase = if view.builder_wood.is_empty() {
                BuilderPhase::SeekWood
            } else {
                BuilderPhase::Trade
            };
        }
        BuilderPhase::SeekWood => {
            if !view.builder_wood.is_empty() {
                brain.phase = BuilderPhase::Trade;
                return;
            }
            if boundary != view.forest_id {
                submit_move(runtime, builder_id, view.forest_id, view.revision);
                return;
            }
            if let Some(tree_id) = view.tree_id {
                if submit_harvest(runtime, builder_id, tree_id) {
                    brain.phase = BuilderPhase::WaitHarvest;
                }
            }
        }
        BuilderPhase::Trade => {
            if view.builder_wood.is_empty() {
                brain.phase = BuilderPhase::SeekWood;
                return;
            }
            if boundary != view.village_id {
                submit_move(runtime, builder_id, view.village_id, view.revision);
                return;
            }
            let Some((offer_id, offerer_id)) = view.open_offer else {
                // Wait for gatherer when exercising fail/recover; otherwise may build alone.
                if brain.try_deferred_fail || brain.deferred_fail_seen || brain.waiting_for_default
                {
                    return;
                }
                if view.builder_knows && pick_build_wood(view).is_some() {
                    brain.phase = BuilderPhase::Build;
                }
                return;
            };
            if offerer_id == builder_id {
                return;
            }
            let Some(payment) = view.builder_wood.first().copied() else {
                return;
            };

            if brain.try_deferred_fail
                && view.builder_stance == ReputationStance::Negative
                && !brain.deferred_fail_seen
            {
                match submit_accept(runtime, builder_id, offer_id, payment, true) {
                    AcceptOutcome::Rejected => {
                        info!(
                            builder = builder_id.get(),
                            "deferred accept rejected (guild stance) — fail path"
                        );
                        brain.deferred_fail_seen = true;
                        brain.try_deferred_fail = false;
                    }
                    AcceptOutcome::Accepted => {
                        brain.try_deferred_fail = false;
                        brain.phase = BuilderPhase::Build;
                    }
                    AcceptOutcome::Other => {}
                }
                return;
            }

            if brain.deferred_fail_seen {
                // Recover with immediate settle.
                if matches!(
                    submit_accept(runtime, builder_id, offer_id, payment, false),
                    AcceptOutcome::Accepted
                ) {
                    info!(
                        builder = builder_id.get(),
                        "immediate accept after deferred fail — recover path"
                    );
                    brain.phase = BuilderPhase::Build;
                }
                return;
            }

            if !brain.waiting_for_default
                && !brain.deferred_fail_seen
                && view.builder_stance != ReputationStance::Negative
                && view.builder_debt.is_none()
            {
                // First social exchange: deferred credit; wait for default before crafting
                // so guild stance stays Negative (craft +2 would cancel default −2).
                if matches!(
                    submit_accept(runtime, builder_id, offer_id, payment, true),
                    AcceptOutcome::Accepted
                ) {
                    brain.waiting_for_default = true;
                    brain.phase = BuilderPhase::Idle;
                }
                return;
            }

            if matches!(
                submit_accept(runtime, builder_id, offer_id, payment, false),
                AcceptOutcome::Accepted
            ) {
                brain.phase = BuilderPhase::Build;
            }
        }
        BuilderPhase::Build => {
            if !view.builder_knows {
                brain.phase = BuilderPhase::Learn;
                return;
            }
            let Some(wood_batch_id) = pick_build_wood(view) else {
                brain.phase = BuilderPhase::SeekWood;
                return;
            };
            if boundary != view.village_id {
                submit_move(runtime, builder_id, view.village_id, view.revision);
                return;
            }
            if submit_build(runtime, builder_id, wood_batch_id) {
                brain.phase = BuilderPhase::WaitBuild;
            }
        }
        BuilderPhase::WaitBuild => {
            brain.phase = BuilderPhase::Remember;
        }
        BuilderPhase::Remember => {
            if !brain.noted && !view.has_guild_note {
                if let Some(gatherer_id) = view.gatherer_id {
                    submit_guild_note(runtime, builder_id, gatherer_id);
                    brain.noted = true;
                }
            } else {
                brain.noted = true;
            }
            brain.phase = BuilderPhase::Teach;
        }
        BuilderPhase::Teach => {
            if view.gatherer_knows {
                brain.phase = BuilderPhase::Idle;
                return;
            }
            let Some(learner_id) = view.gatherer_id else {
                return;
            };
            if boundary != view.village_id {
                submit_move(runtime, builder_id, view.village_id, view.revision);
                return;
            }
            if view.gatherer_boundary != Some(view.village_id) {
                return;
            }
            if submit_teach(runtime, builder_id, learner_id) {
                brain.phase = BuilderPhase::Idle;
            }
        }
        BuilderPhase::Idle => {
            // Opportunistic teach whenever learner is co-located.
            if view.builder_knows
                && !view.gatherer_knows
                && view.gatherer_boundary == Some(boundary)
                && boundary == view.village_id
            {
                if let Some(learner_id) = view.gatherer_id {
                    let _ = submit_teach(runtime, builder_id, learner_id);
                    return;
                }
            }
            if brain.waiting_for_default {
                if view.builder_debt.is_some() {
                    return;
                }
                if view.builder_stance == ReputationStance::Negative {
                    brain.waiting_for_default = false;
                    brain.try_deferred_fail = true;
                } else {
                    // Default cleared without Negative — continue production.
                    brain.waiting_for_default = false;
                    brain.phase = BuilderPhase::Build;
                    return;
                }
            }
            // Fail path: try deferred reject, then immediate recover, then produce/teach.
            if brain.try_deferred_fail || brain.deferred_fail_seen {
                if view.open_offer.is_some() {
                    if view.builder_wood.is_empty() {
                        brain.phase = BuilderPhase::SeekWood;
                    } else {
                        brain.phase = BuilderPhase::Trade;
                    }
                } else if view.builder_wood.is_empty() {
                    brain.phase = BuilderPhase::SeekWood;
                }
                return;
            }
            if !view.gatherer_knows {
                brain.phase = BuilderPhase::Teach;
            } else if pick_build_wood(view).is_some() {
                brain.phase = BuilderPhase::Build;
            }
        }
    }
}

enum AcceptOutcome {
    Accepted,
    Rejected,
    Other,
}

fn submit_move(
    runtime: &mut Runtime,
    entity_id: EntityId,
    to_boundary_id: BoundaryId,
    expected_revision: Revision,
) {
    let action_id: ActionId = runtime.next_action_id();
    match runtime.submit(Action::MoveEntity {
        action_id,
        entity_id,
        to_boundary_id,
        expected_revision,
        initiated_by: None,
    }) {
        Ok(ActionResult::Accepted(_)) => {
            debug!(
                entity = entity_id.get(),
                to = to_boundary_id.get(),
                "agent move"
            );
        }
        Ok(ActionResult::Rejected { reason }) => {
            warn!(entity = entity_id.get(), %reason, "agent move rejected");
        }
        Ok(ActionResult::Duplicate(_)) => {}
        Err(error) => warn!(entity = entity_id.get(), %error, "agent move failed"),
    }
}

fn submit_harvest(runtime: &mut Runtime, harvester_id: EntityId, tree_id: EntityId) -> bool {
    let action_id = runtime.next_action_id();
    match runtime.submit(Action::HarvestTree {
        action_id,
        tree_id,
        harvester_id,
        initiated_by: None,
    }) {
        Ok(ActionResult::Accepted(_)) => {
            info!(
                entity = harvester_id.get(),
                tree = tree_id.get(),
                "agent harvest"
            );
            true
        }
        Ok(ActionResult::Rejected { reason }) => {
            warn!(entity = harvester_id.get(), %reason, "agent harvest rejected");
            false
        }
        Ok(ActionResult::Duplicate(_)) => false,
        Err(error) => {
            warn!(entity = harvester_id.get(), %error, "agent harvest failed");
            false
        }
    }
}

fn submit_offer(runtime: &mut Runtime, offerer_id: EntityId, offered_batch_id: EntityId) {
    let action_id = runtime.next_action_id();
    match runtime.submit(Action::CreateBarterOffer {
        action_id,
        offerer_id,
        offered_batch_id,
        initiated_by: None,
    }) {
        Ok(ActionResult::Accepted(_)) => {
            info!(
                entity = offerer_id.get(),
                batch = offered_batch_id.get(),
                "agent offer"
            );
        }
        Ok(ActionResult::Rejected { reason }) => {
            warn!(entity = offerer_id.get(), %reason, "agent offer rejected");
        }
        Ok(ActionResult::Duplicate(_)) => {}
        Err(error) => warn!(entity = offerer_id.get(), %error, "agent offer failed"),
    }
}

fn submit_accept(
    runtime: &mut Runtime,
    acceptor_id: EntityId,
    offer_id: EntityId,
    payment_batch_id: EntityId,
    deferred: bool,
) -> AcceptOutcome {
    let action_id = runtime.next_action_id();
    match runtime.submit(Action::AcceptOffer {
        action_id,
        offer_id,
        acceptor_id,
        payment_batch_id,
        deferred,
        initiated_by: None,
    }) {
        Ok(ActionResult::Accepted(_)) => {
            info!(
                entity = acceptor_id.get(),
                offer = offer_id.get(),
                deferred,
                "agent accept"
            );
            AcceptOutcome::Accepted
        }
        Ok(ActionResult::Rejected { reason }) => {
            warn!(entity = acceptor_id.get(), %reason, deferred, "agent accept rejected");
            AcceptOutcome::Rejected
        }
        Ok(ActionResult::Duplicate(_)) => AcceptOutcome::Other,
        Err(error) => {
            warn!(entity = acceptor_id.get(), %error, "agent accept failed");
            AcceptOutcome::Other
        }
    }
}

fn submit_learn(runtime: &mut Runtime, entity_id: EntityId) {
    let action_id = runtime.next_action_id();
    match runtime.submit(Action::LearnShelterRecipe {
        action_id,
        entity_id,
        initiated_by: None,
    }) {
        Ok(ActionResult::Accepted(_)) => {
            info!(entity = entity_id.get(), "agent learn");
        }
        Ok(ActionResult::Rejected { reason }) => {
            warn!(entity = entity_id.get(), %reason, "agent learn rejected");
        }
        Ok(ActionResult::Duplicate(_)) => {}
        Err(error) => warn!(entity = entity_id.get(), %error, "agent learn failed"),
    }
}

fn submit_build(runtime: &mut Runtime, builder_id: EntityId, wood_batch_id: EntityId) -> bool {
    let action_id = runtime.next_action_id();
    match runtime.submit(Action::StartBuildShelter {
        action_id,
        builder_id,
        wood_batch_id,
        initiated_by: None,
    }) {
        Ok(ActionResult::Accepted(_)) => {
            info!(
                entity = builder_id.get(),
                batch = wood_batch_id.get(),
                "agent build"
            );
            true
        }
        Ok(ActionResult::Rejected { reason }) => {
            warn!(entity = builder_id.get(), %reason, "agent build rejected");
            false
        }
        Ok(ActionResult::Duplicate(_)) => false,
        Err(error) => {
            warn!(entity = builder_id.get(), %error, "agent build failed");
            false
        }
    }
}

fn submit_teach(runtime: &mut Runtime, teacher_id: EntityId, learner_id: EntityId) -> bool {
    let action_id = runtime.next_action_id();
    match runtime.submit(Action::TeachShelterRecipe {
        action_id,
        teacher_id,
        learner_id,
        initiated_by: None,
    }) {
        Ok(ActionResult::Accepted(_)) => {
            info!(
                teacher = teacher_id.get(),
                learner = learner_id.get(),
                "agent teach"
            );
            true
        }
        Ok(ActionResult::Rejected { reason }) => {
            warn!(teacher = teacher_id.get(), %reason, "agent teach rejected");
            false
        }
        Ok(ActionResult::Duplicate(_)) => false,
        Err(error) => {
            warn!(teacher = teacher_id.get(), %error, "agent teach failed");
            false
        }
    }
}

fn submit_guild_note(runtime: &mut Runtime, author_id: EntityId, subject_id: EntityId) {
    let action_id = runtime.next_action_id();
    match runtime.submit(Action::RecordPrivateReputationNote {
        action_id,
        author_id,
        subject_id,
        label: GUILD_RECORD_LABEL.into(),
        initiated_by: None,
    }) {
        Ok(ActionResult::Accepted(_)) => {
            info!(
                author = author_id.get(),
                subject = subject_id.get(),
                "agent guild_record note"
            );
        }
        Ok(ActionResult::Rejected { reason }) => {
            warn!(author = author_id.get(), %reason, "agent note rejected");
        }
        Ok(ActionResult::Duplicate(_)) => {}
        Err(error) => warn!(author = author_id.get(), %error, "agent note failed"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_events::{
        DomainEvent, EVENT_CRAFTING_PROCESS_COMPLETED, EVENT_DEBT_DEFAULTED,
        EVENT_EXCHANGE_COMPLETED, EVENT_OFFER_ACCEPTED, EVENT_PRIVATE_REPUTATION_NOTE_RECORDED,
        EVENT_RECIPE_KNOWLEDGE_ACQUIRED, EVENT_TREE_HARVESTED,
    };
    use nexus_runtime::Runtime;

    #[test]
    #[allow(clippy::too_many_lines)]
    fn horizon_iv_autonomy_without_players() {
        let mut runtime = Runtime::bootstrap_playable("h4", "traveler").expect("boot");
        runtime.ensure_builders_guild_policy().expect("guild");
        runtime.ensure_harvestable_trees(8).expect("trees");
        runtime.ensure_named_traveler("gatherer").expect("gatherer");
        runtime.ensure_named_traveler("builder").expect("builder");

        let roster = AgentRoster {
            gatherers: runtime
                .state()
                .map(|state| {
                    state
                        .entities
                        .values()
                        .filter(|e| e.name.eq_ignore_ascii_case("gatherer"))
                        .map(|e| e.id)
                        .collect()
                })
                .unwrap_or_default(),
            builders: runtime
                .state()
                .map(|state| {
                    state
                        .entities
                        .values()
                        .filter(|e| e.name.eq_ignore_ascii_case("builder"))
                        .map(|e| e.id)
                        .collect()
                })
                .unwrap_or_default(),
        };
        let mut agents = AgentController::with_roster(roster);
        let active = HashSet::new();
        let mut deferred_reject_logged = false;

        for _ in 0..500 {
            let _ = runtime.tick();
            let needs_trees = runtime.state().is_some_and(|state| {
                !state
                    .entities
                    .values()
                    .any(|entity| entity.kind == EntityKind::Tree)
            });
            if needs_trees {
                let _ = runtime.ensure_harvestable_trees(2);
            }
            agents.step(&mut runtime, &active);

            if agents.builder.deferred_fail_seen {
                deferred_reject_logged = true;
            }

            let events = runtime.events();
            let gathered = events.iter().any(|e| e.type_name() == EVENT_TREE_HARVESTED);
            let produced = events
                .iter()
                .any(|e| e.type_name() == EVENT_CRAFTING_PROCESS_COMPLETED);
            let exchanged = events.iter().any(|e| {
                e.type_name() == EVENT_EXCHANGE_COMPLETED || e.type_name() == EVENT_OFFER_ACCEPTED
            });
            let taught = events.iter().any(|e| {
                e.type_name() == EVENT_RECIPE_KNOWLEDGE_ACQUIRED
                    && matches!(
                        &e.payload,
                        DomainEvent::RecipeKnowledgeAcquired { source, .. }
                            if source.starts_with("taught:")
                    )
            });
            let remembered = events
                .iter()
                .any(|e| e.type_name() == EVENT_PRIVATE_REPUTATION_NOTE_RECORDED);
            let failed_default = events.iter().any(|e| e.type_name() == EVENT_DEBT_DEFAULTED);
            let maintained = events.iter().any(|e| {
                matches!(
                    &e.payload,
                    DomainEvent::ForestRegrowthScheduled { .. }
                        | DomainEvent::SaplingPlanted { .. }
                        | DomainEvent::DebtRepaid { .. }
                )
            });
            let recovered = deferred_reject_logged
                && events
                    .iter()
                    .any(|e| e.type_name() == EVENT_EXCHANGE_COMPLETED);

            if gathered
                && produced
                && exchanged
                && taught
                && remembered
                && failed_default
                && maintained
                && recovered
            {
                return;
            }
        }

        let events = runtime.events();
        panic!(
            "horizon IV autonomy gate incomplete after 500 ticks; harvested={} crafted={} offered_accepted={} taught={} noted={} defaulted={} deferred_fail={} exchange={}",
            events.iter().any(|e| e.type_name() == EVENT_TREE_HARVESTED),
            events
                .iter()
                .any(|e| e.type_name() == EVENT_CRAFTING_PROCESS_COMPLETED),
            events.iter().any(|e| e.type_name() == EVENT_OFFER_ACCEPTED),
            events
                .iter()
                .any(|e| e.type_name() == EVENT_RECIPE_KNOWLEDGE_ACQUIRED),
            events
                .iter()
                .any(|e| e.type_name() == EVENT_PRIVATE_REPUTATION_NOTE_RECORDED),
            events.iter().any(|e| e.type_name() == EVENT_DEBT_DEFAULTED),
            agents.builder.deferred_fail_seen,
            events
                .iter()
                .any(|e| e.type_name() == EVENT_EXCHANGE_COMPLETED),
        );
    }
}

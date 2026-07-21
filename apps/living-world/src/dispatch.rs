//! Client message routing (no domain resolution).

use std::net::TcpStream;
use std::sync::Mutex;

use nexus_core::PlayerId;
use nexus_protocol::{
    ActionOutcome, ClientAction, ClientMessage, PROTOCOL_NAME, PROTOCOL_VERSION, QueryResultBody,
    ServerMessage, SessionRole,
};
use tracing::info;

use crate::actions::{
    hash_client_action, submit_accept_offer, submit_attack, submit_cancel_craft,
    submit_cancel_harvest, submit_cancel_offer, submit_create_offer, submit_harvest_tree,
    submit_learn_recipe, submit_move, submit_observe, submit_repay_debt, submit_revoke_control,
    submit_start_build, submit_teach,
};
use crate::host::WorldHost;
use crate::projection::{
    current_revision, projection_text, resolve_outcome, send_projection_snapshot,
    send_projection_update,
};
use crate::session::{
    SessionContext, open_session_by_role, reject_controller_action, reject_role_gate,
    require_session,
};
use crate::wire::send;

/// Handles one Client message. Returns `true` when the Session should end.
#[allow(clippy::too_many_lines)]
pub(crate) fn dispatch(
    writer: &mut TcpStream,
    host: &Mutex<WorldHost>,
    session_id: u64,
    session: &mut SessionContext,
    request: ClientMessage,
) -> std::io::Result<bool> {
    match request {
        ClientMessage::Hello { protocol_version } => {
            if protocol_version != PROTOCOL_VERSION {
                send(
                    writer,
                    &ServerMessage::Error {
                        message: format!(
                            "unsupported protocol version {protocol_version}; upgrade Client to nexus-wire v{PROTOCOL_VERSION}"
                        ),
                    },
                )?;
                return Ok(true);
            }
            send(
                writer,
                &ServerMessage::HelloAck {
                    protocol_version: PROTOCOL_VERSION,
                    protocol_name: PROTOCOL_NAME.into(),
                },
            )?;
        }
        ClientMessage::SessionOpen {
            client_name,
            role,
            credential,
        } => {
            if let Some(message) = reject_role_gate(host, role) {
                send(writer, &ServerMessage::Error { message })?;
                return Ok(true);
            }
            if client_name.len() > 64 || client_name.trim().is_empty() {
                send(
                    writer,
                    &ServerMessage::Error {
                        message: "invalid client_name".into(),
                    },
                )?;
                return Ok(true);
            }
            let opened = match open_session_by_role(host, &client_name, role, credential) {
                Ok(opened) => opened,
                Err(error) => {
                    send(
                        writer,
                        &ServerMessage::Error {
                            message: error.to_string(),
                        },
                    )?;
                    return Ok(true);
                }
            };
            session.open = true;
            session.role = Some(role);
            session.observer_id = Some(opened.observer_id);
            session.player_id = opened.player_id;
            session.client_name.clone_from(&client_name);
            info!(
                %session_id,
                %client_name,
                ?role,
                observer_id = opened.observer_id.get(),
                player_id = opened.player_id.map(PlayerId::get),
                "session opened"
            );
            send(
                writer,
                &ServerMessage::SessionOpened {
                    session_id,
                    observer_id: opened.observer_id.get(),
                    player_id: opened.player_id.map(PlayerId::get),
                    resume_token: opened.resume_token,
                },
            )?;
            send_projection_snapshot(writer, host, opened.observer_id)?;
            session.subscription_cursor = current_revision(host);
        }
        ClientMessage::QueryExecute {
            query_id,
            query,
            action_id,
        } => {
            if !require_session(writer, session)? {
                return Ok(false);
            }
            let observer = session.observer_id.expect("open session has observer");
            match query.as_str() {
                "look" => {
                    let (revision, text) = projection_text(host, observer)?;
                    send(
                        writer,
                        &ServerMessage::QueryResult {
                            query_id,
                            result: QueryResultBody::Projection { revision, text },
                        },
                    )?;
                }
                "action.outcome" => {
                    let Some(action_id) = action_id else {
                        send(
                            writer,
                            &ServerMessage::Error {
                                message: "action.outcome requires action_id".into(),
                            },
                        )?;
                        return Ok(false);
                    };
                    let outcome = resolve_outcome(host, observer, action_id)?;
                    send(
                        writer,
                        &ServerMessage::QueryResult {
                            query_id,
                            result: QueryResultBody::ActionOutcome { action_id, outcome },
                        },
                    )?;
                }
                other => {
                    send(
                        writer,
                        &ServerMessage::Error {
                            message: format!("unknown query: {other}"),
                        },
                    )?;
                }
            }
        }
        ClientMessage::ActionSubmit { action_id, action } => {
            if !require_session(writer, session)? {
                return Ok(false);
            }
            if matches!(session.role, Some(SessionRole::Observer)) {
                send(
                    writer,
                    &ServerMessage::ActionResult {
                        action_id,
                        outcome: ActionOutcome::Rejected {
                            reason: "observer sessions may not submit Actions".into(),
                        },
                    },
                )?;
                return Ok(false);
            }
            if let Some(reason) = reject_controller_action(session.role, &action) {
                send(
                    writer,
                    &ServerMessage::ActionResult {
                        action_id,
                        outcome: ActionOutcome::Rejected { reason },
                    },
                )?;
                return Ok(false);
            }
            let observer = session.observer_id.expect("open session has observer");
            let Some(player) = session.player_id else {
                send(
                    writer,
                    &ServerMessage::ActionResult {
                        action_id,
                        outcome: ActionOutcome::Rejected {
                            reason: "session has no player".into(),
                        },
                    },
                )?;
                return Ok(false);
            };
            let payload_hash = hash_client_action(&action);
            let outcome = match action {
                ClientAction::Move {
                    to_boundary,
                    expected_revision,
                } => submit_move(
                    host,
                    observer,
                    player,
                    action_id,
                    payload_hash,
                    &to_boundary,
                    expected_revision,
                ),
                ClientAction::RevokeControl => {
                    submit_revoke_control(host, observer, player, action_id, payload_hash)
                }
                ClientAction::HarvestTree { tree_id } => {
                    submit_harvest_tree(host, observer, player, action_id, payload_hash, tree_id)
                }
                ClientAction::CancelHarvestProcess => {
                    submit_cancel_harvest(host, observer, player, action_id, payload_hash)
                }
                ClientAction::LearnShelterRecipe => {
                    submit_learn_recipe(host, observer, player, action_id, payload_hash)
                }
                ClientAction::StartBuildShelter => {
                    submit_start_build(host, observer, player, action_id, payload_hash)
                }
                ClientAction::CancelCraftingProcess => {
                    submit_cancel_craft(host, observer, player, action_id, payload_hash)
                }
                ClientAction::TeachShelterRecipe { learner_id } => {
                    submit_teach(host, observer, player, action_id, payload_hash, learner_id)
                }
                ClientAction::ObserveShelterBuild => {
                    submit_observe(host, observer, player, action_id, payload_hash)
                }
                ClientAction::CreateBarterOffer => {
                    submit_create_offer(host, observer, player, action_id, payload_hash)
                }
                ClientAction::AcceptOffer { offer_id, deferred } => submit_accept_offer(
                    host,
                    observer,
                    player,
                    action_id,
                    payload_hash,
                    offer_id,
                    deferred,
                ),
                ClientAction::CancelOffer { offer_id } => {
                    submit_cancel_offer(host, observer, player, action_id, payload_hash, offer_id)
                }
                ClientAction::RepayDebt { debt_id } => {
                    submit_repay_debt(host, observer, player, action_id, payload_hash, debt_id)
                }
                ClientAction::Attack { target_id } => {
                    submit_attack(host, observer, player, action_id, payload_hash, target_id)
                }
            };
            send(
                writer,
                &ServerMessage::ActionResult {
                    action_id,
                    outcome: outcome.clone(),
                },
            )?;
            if matches!(outcome, ActionOutcome::Accepted | ActionOutcome::Duplicate) {
                let from = session.subscription_cursor.unwrap_or(0);
                send_projection_update(writer, host, observer, from)?;
                session.subscription_cursor = current_revision(host);
            }
        }
        ClientMessage::SubscriptionCreate {
            subscription_id,
            cursor,
        } => {
            if !require_session(writer, session)? {
                return Ok(false);
            }
            let observer = session.observer_id.expect("open session has observer");
            let current = current_revision(host).unwrap_or(0);
            send(
                writer,
                &ServerMessage::SubscriptionCreated {
                    subscription_id,
                    cursor: current,
                },
            )?;
            match cursor {
                Some(from) if from < current => {
                    send_projection_update(writer, host, observer, from)?;
                }
                Some(from) if from == current => {}
                _ => {
                    send_projection_snapshot(writer, host, observer)?;
                }
            }
            session.subscription_cursor = Some(current);
        }
        ClientMessage::ActionResolve { action_id } => {
            if !require_session(writer, session)? {
                return Ok(false);
            }
            let observer = session.observer_id.expect("open session has observer");
            let outcome =
                resolve_outcome(host, observer, action_id)?.unwrap_or(ActionOutcome::Rejected {
                    reason: "action outcome unknown".into(),
                });
            send(writer, &ServerMessage::ActionResult { action_id, outcome })?;
        }
        ClientMessage::SessionClose => {
            info!(%session_id, "session closed by client");
            return Ok(true);
        }
    }
    Ok(false)
}

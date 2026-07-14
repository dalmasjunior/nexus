//! TCP World server exposing EARST only through observer protocol messages.

use std::env;
use std::fmt::Write as _;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use nexus_core::{AccountId, EntityId, ObserverId, PlayerId, Revision};
use nexus_domain::{Action, CatchUpPolicy, EntityKind, Lens};
use nexus_protocol::{
    ActionOutcome, ClientAction, ClientMessage, PROTOCOL_NAME, PROTOCOL_VERSION, QueryResultBody,
    ServerMessage, decode_line, encode_line,
};
use nexus_runtime::{ActionResult, Runtime, StoredActionOutcome};
use tracing::{info, warn};

/// Boots or restores a durable playable World and accepts Client connections forever.
pub fn serve(bind: &str, data_dir: &str) -> std::io::Result<()> {
    let journal_path = std::path::Path::new(data_dir).join("events.sqlite");
    info!(path = %journal_path.display(), "opening durable event journal");
    let catch_up = CatchUpPolicy::from_env();
    info!(?catch_up, "downtime catch-up policy");
    let mut runtime = Runtime::open_or_bootstrap_sqlite_with_catch_up(
        &journal_path,
        "living-world",
        "traveler",
        catch_up,
    )
    .map_err(|error| std::io::Error::other(error.to_string()))?;
    runtime
        .ensure_harvestable_tree()
        .map_err(|error| std::io::Error::other(error.to_string()))?;
    runtime
        .ensure_builders_guild_policy()
        .map_err(|error| std::io::Error::other(error.to_string()))?;
    let state = Arc::new(Mutex::new(WorldHost { runtime }));
    spawn_world_ticker(Arc::clone(&state));
    let listener = TcpListener::bind(bind)?;
    info!(%bind, "Living World listening for Clients");

    let mut next_session_id = 1_u64;
    for connection in listener.incoming() {
        match connection {
            Ok(stream) => {
                let session_id = next_session_id;
                next_session_id += 1;
                let state = Arc::clone(&state);
                thread::spawn(move || {
                    if let Err(error) = handle_client(stream, &state, session_id) {
                        warn!(%session_id, %error, "client session ended with error");
                    }
                });
            }
            Err(error) => warn!(%error, "failed to accept client"),
        }
    }
    Ok(())
}

struct WorldHost {
    runtime: Runtime,
}

struct SessionContext {
    open: bool,
    observer_id: Option<ObserverId>,
    player_id: Option<PlayerId>,
    subscription_cursor: Option<u64>,
}

/// Advances World Time without requiring connected Clients.
fn spawn_world_ticker(host: Arc<Mutex<WorldHost>>) {
    let tick_ms = env::var("NEXUS_TICK_MS")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(1_000);
    if tick_ms == 0 {
        info!("world ticker disabled (NEXUS_TICK_MS=0)");
        return;
    }

    thread::spawn(move || {
        info!(tick_ms, "world ticker started");
        loop {
            thread::sleep(Duration::from_millis(tick_ms));
            let mut host = host.lock().expect("host lock");
            match host.runtime.tick() {
                Ok(result) if result.is_accepted() => {
                    let time = host
                        .runtime
                        .state()
                        .map(|state| state.clock.time.get())
                        .unwrap_or_default();
                    info!(world_time = time, "world time advanced");
                }
                Ok(_) => {}
                Err(error) => warn!(%error, "world tick failed"),
            }
        }
    });
}

fn handle_client(
    stream: TcpStream,
    host: &Arc<Mutex<WorldHost>>,
    session_id: u64,
) -> std::io::Result<()> {
    let peer = stream
        .peer_addr()
        .map_or_else(|_| "unknown".into(), |addr| addr.to_string());
    info!(%session_id, %peer, "client connected");

    let mut writer = stream.try_clone()?;
    let reader = BufReader::new(stream);
    let mut session = SessionContext {
        open: false,
        observer_id: None,
        player_id: None,
        subscription_cursor: None,
    };

    for line in reader.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }

        let Ok(request) = decode_line::<ClientMessage>(&line) else {
            send(
                &mut writer,
                &ServerMessage::Error {
                    message: "invalid protocol payload".into(),
                },
            )?;
            continue;
        };

        if dispatch(&mut writer, host, session_id, &mut session, request)? {
            break;
        }
    }

    info!(%session_id, "client disconnected");
    Ok(())
}

/// Handles one Client message. Returns `true` when the Session should end.
#[allow(clippy::too_many_lines)]
fn dispatch(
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
                            "unsupported protocol version {protocol_version}; runtime speaks {PROTOCOL_VERSION}"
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
            observer_id,
            player_id,
        } => {
            let observer = open_observer(host, &client_name, observer_id)?;
            let player = open_player(host, &client_name, player_id)?;
            session.open = true;
            session.observer_id = Some(observer);
            session.player_id = Some(player);
            info!(
                %session_id,
                %client_name,
                observer_id = observer.get(),
                player_id = player.get(),
                "session opened"
            );
            send(
                writer,
                &ServerMessage::SessionOpened {
                    session_id,
                    observer_id: observer.get(),
                    player_id: player.get(),
                },
            )?;
            send_projection_snapshot(writer, host, observer)?;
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
            let observer = session.observer_id.expect("open session has observer");
            let player = session.player_id.expect("open session has player");
            let outcome = match action {
                ClientAction::Move {
                    to_boundary,
                    expected_revision,
                } => submit_move(
                    host,
                    observer,
                    player,
                    action_id,
                    &to_boundary,
                    expected_revision,
                ),
                ClientAction::RevokeControl => {
                    submit_revoke_control(host, observer, player, action_id)
                }
                ClientAction::HarvestTree => submit_harvest_tree(host, observer, player, action_id),
                ClientAction::LearnShelterRecipe => {
                    submit_learn_recipe(host, observer, player, action_id)
                }
                ClientAction::StartBuildShelter => {
                    submit_start_build(host, observer, player, action_id)
                }
                ClientAction::CancelCraftingProcess => {
                    submit_cancel_craft(host, observer, player, action_id)
                }
                ClientAction::TeachShelterRecipe { learner_id } => {
                    submit_teach(host, observer, player, action_id, learner_id)
                }
                ClientAction::ObserveShelterBuild => {
                    submit_observe(host, observer, player, action_id)
                }
                ClientAction::CreateBarterOffer => {
                    submit_create_offer(host, observer, player, action_id)
                }
                ClientAction::AcceptOffer {
                    offer_id,
                    deferred,
                } => submit_accept_offer(host, observer, player, action_id, offer_id, deferred),
                ClientAction::CancelOffer { offer_id } => {
                    submit_cancel_offer(host, observer, player, action_id, offer_id)
                }
                ClientAction::RepayDebt { debt_id } => {
                    submit_repay_debt(host, observer, player, action_id, debt_id)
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

fn open_observer(
    host: &Mutex<WorldHost>,
    client_name: &str,
    resume: Option<u64>,
) -> std::io::Result<ObserverId> {
    let mut host = host.lock().expect("host lock");
    if let Some(raw) = resume {
        let observer_id = ObserverId::new(raw);
        if host
            .runtime
            .get_observer(observer_id)
            .map_err(|error| std::io::Error::other(error.to_string()))?
            .is_some()
        {
            return Ok(observer_id);
        }
        return Err(std::io::Error::other("unknown observer_id"));
    }
    host.runtime
        .create_observer(client_name, &Lens::embodied_traveler())
        .map_err(|error| std::io::Error::other(error.to_string()))
}

fn open_player(
    host: &Mutex<WorldHost>,
    client_name: &str,
    resume: Option<u64>,
) -> std::io::Result<PlayerId> {
    let mut host = host.lock().expect("host lock");
    if let Some(raw) = resume {
        let player_id = PlayerId::new(raw);
        let Some(state) = host.runtime.state() else {
            return Err(std::io::Error::other("world missing"));
        };
        if state.players.contains_key(&player_id) {
            return Ok(player_id);
        }
        return Err(std::io::Error::other("unknown player_id"));
    }

    let known_players: std::collections::BTreeSet<PlayerId> = host
        .runtime
        .state()
        .map(|state| state.players.keys().copied().collect())
        .unwrap_or_default();

    let action_id = host.runtime.next_action_id();
    let account_id = AccountId::new(action_id.get());
    match host.runtime.submit(Action::CreatePlayer {
        action_id,
        account_id,
        display_name: client_name.into(),
    }) {
        Ok(ActionResult::Accepted(_) | ActionResult::Duplicate(_)) => {}
        Ok(ActionResult::Rejected { reason }) => {
            return Err(std::io::Error::other(reason));
        }
        Err(error) => return Err(std::io::Error::other(error.to_string())),
    }

    let player_id = host
        .runtime
        .state()
        .and_then(|state| {
            state
                .players
                .keys()
                .copied()
                .find(|player_id| !known_players.contains(player_id))
        })
        .ok_or_else(|| std::io::Error::other("player creation produced no identity"))?;

    maybe_grant_primary_traveler(&mut host, player_id)?;
    Ok(player_id)
}

/// Grants the primary traveler to a newly created Player when nobody controls it yet.
fn maybe_grant_primary_traveler(host: &mut WorldHost, player_id: PlayerId) -> std::io::Result<()> {
    let Some(state) = host.runtime.state() else {
        return Ok(());
    };
    let Some(traveler) = state
        .entities
        .values()
        .find(|entity| entity.kind == EntityKind::Traveler)
    else {
        return Ok(());
    };
    let traveler_id = traveler.id;
    let already_controlled = state
        .controls
        .values()
        .any(|grant| grant.entity_id == traveler_id);
    if already_controlled {
        return Ok(());
    }

    let action_id = host.runtime.next_action_id();
    match host.runtime.submit(Action::GrantEntityControl {
        action_id,
        player_id,
        entity_id: traveler_id,
    }) {
        Ok(ActionResult::Accepted(_) | ActionResult::Duplicate(_)) => Ok(()),
        Ok(ActionResult::Rejected { reason }) => Err(std::io::Error::other(reason)),
        Err(error) => Err(std::io::Error::other(error.to_string())),
    }
}

fn require_session(writer: &mut TcpStream, session: &SessionContext) -> std::io::Result<bool> {
    if session.open {
        return Ok(true);
    }
    send(
        writer,
        &ServerMessage::Error {
            message: "session not open".into(),
        },
    )?;
    Ok(false)
}

fn controlled_entity(state: &nexus_domain::WorldState, player_id: PlayerId) -> Option<EntityId> {
    state.entities_controlled_by(player_id).into_iter().next()
}

fn submit_move(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
    to_boundary: &str,
    expected_revision: u64,
) -> ActionOutcome {
    let mut host = host.lock().expect("host lock");
    if let Ok(Some(existing)) = host
        .runtime
        .observer_action_outcome(observer_id, client_action_id)
    {
        return stored_to_wire(existing);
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

    let outcome = submit_action(&mut host, action);
    remember_outcome(&mut host, observer_id, client_action_id, outcome)
}

fn submit_harvest_tree(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
) -> ActionOutcome {
    let mut host = host.lock().expect("host lock");
    if let Ok(Some(existing)) = host
        .runtime
        .observer_action_outcome(observer_id, client_action_id)
    {
        return stored_to_wire(existing);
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
    let Some(tree_id) = state
        .entities
        .values()
        .find(|entity| {
            entity.kind == EntityKind::Tree && entity.boundary_id == harvester.boundary_id
        })
        .map(|entity| entity.id)
    else {
        return ActionOutcome::Rejected {
            reason: "no tree in current boundary".into(),
        };
    };
    let action = Action::HarvestTree {
        action_id: host.runtime.next_action_id(),
        tree_id,
        harvester_id,
        initiated_by: Some(player_id),
    };
    let outcome = submit_action(&mut host, action);
    remember_outcome(&mut host, observer_id, client_action_id, outcome)
}

fn submit_learn_recipe(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
) -> ActionOutcome {
    let mut host = host.lock().expect("host lock");
    if let Ok(Some(existing)) = host
        .runtime
        .observer_action_outcome(observer_id, client_action_id)
    {
        return stored_to_wire(existing);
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
    let outcome = submit_action(&mut host, action);
    remember_outcome(&mut host, observer_id, client_action_id, outcome)
}

fn submit_start_build(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
) -> ActionOutcome {
    let mut host = host.lock().expect("host lock");
    if let Ok(Some(existing)) = host
        .runtime
        .observer_action_outcome(observer_id, client_action_id)
    {
        return stored_to_wire(existing);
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
    let outcome = submit_action(&mut host, action);
    remember_outcome(&mut host, observer_id, client_action_id, outcome)
}

fn submit_cancel_craft(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
) -> ActionOutcome {
    let mut host = host.lock().expect("host lock");
    if let Ok(Some(existing)) = host
        .runtime
        .observer_action_outcome(observer_id, client_action_id)
    {
        return stored_to_wire(existing);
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
    let outcome = submit_action(&mut host, action);
    remember_outcome(&mut host, observer_id, client_action_id, outcome)
}

fn submit_teach(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
    learner_id: u64,
) -> ActionOutcome {
    let mut host = host.lock().expect("host lock");
    if let Ok(Some(existing)) = host
        .runtime
        .observer_action_outcome(observer_id, client_action_id)
    {
        return stored_to_wire(existing);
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
    let outcome = submit_action(&mut host, action);
    remember_outcome(&mut host, observer_id, client_action_id, outcome)
}

fn submit_observe(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
) -> ActionOutcome {
    let mut host = host.lock().expect("host lock");
    if let Ok(Some(existing)) = host
        .runtime
        .observer_action_outcome(observer_id, client_action_id)
    {
        return stored_to_wire(existing);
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
    let outcome = submit_action(&mut host, action);
    remember_outcome(&mut host, observer_id, client_action_id, outcome)
}

fn submit_create_offer(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
) -> ActionOutcome {
    let mut host = host.lock().expect("host lock");
    if let Ok(Some(existing)) = host
        .runtime
        .observer_action_outcome(observer_id, client_action_id)
    {
        return stored_to_wire(existing);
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
    let outcome = submit_action(&mut host, action);
    remember_outcome(&mut host, observer_id, client_action_id, outcome)
}

fn submit_accept_offer(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
    offer_id: u64,
    deferred: bool,
) -> ActionOutcome {
    let mut host = host.lock().expect("host lock");
    if let Ok(Some(existing)) = host
        .runtime
        .observer_action_outcome(observer_id, client_action_id)
    {
        return stored_to_wire(existing);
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
    let outcome = submit_action(&mut host, action);
    remember_outcome(&mut host, observer_id, client_action_id, outcome)
}

fn submit_cancel_offer(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
    offer_id: u64,
) -> ActionOutcome {
    let mut host = host.lock().expect("host lock");
    if let Ok(Some(existing)) = host
        .runtime
        .observer_action_outcome(observer_id, client_action_id)
    {
        return stored_to_wire(existing);
    }
    let action = Action::CancelOffer {
        action_id: host.runtime.next_action_id(),
        offer_id: EntityId::new(offer_id),
        initiated_by: Some(player_id),
    };
    let outcome = submit_action(&mut host, action);
    remember_outcome(&mut host, observer_id, client_action_id, outcome)
}

fn submit_repay_debt(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
    debt_id: u64,
) -> ActionOutcome {
    let mut host = host.lock().expect("host lock");
    if let Ok(Some(existing)) = host
        .runtime
        .observer_action_outcome(observer_id, client_action_id)
    {
        return stored_to_wire(existing);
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
    let outcome = submit_action(&mut host, action);
    remember_outcome(&mut host, observer_id, client_action_id, outcome)
}

fn submit_revoke_control(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
) -> ActionOutcome {
    let mut host = host.lock().expect("host lock");
    if let Ok(Some(existing)) = host
        .runtime
        .observer_action_outcome(observer_id, client_action_id)
    {
        return stored_to_wire(existing);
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
    let outcome = submit_action(&mut host, action);
    remember_outcome(&mut host, observer_id, client_action_id, outcome)
}

fn submit_action(host: &mut WorldHost, action: Action) -> ActionOutcome {
    match host.runtime.submit(action) {
        Ok(ActionResult::Accepted(_)) => ActionOutcome::Accepted,
        Ok(ActionResult::Duplicate(_)) => ActionOutcome::Duplicate,
        Ok(ActionResult::Rejected { reason }) => ActionOutcome::Rejected { reason },
        Err(error) => ActionOutcome::Rejected {
            reason: error.to_string(),
        },
    }
}

fn remember_outcome(
    host: &mut WorldHost,
    observer_id: ObserverId,
    client_action_id: u64,
    outcome: ActionOutcome,
) -> ActionOutcome {
    let _ = host.runtime.remember_observer_action(
        observer_id,
        client_action_id,
        &wire_to_stored(&outcome),
    );
    outcome
}

fn resolve_outcome(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    action_id: u64,
) -> std::io::Result<Option<ActionOutcome>> {
    let host = host.lock().expect("host lock");
    let stored = host
        .runtime
        .observer_action_outcome(observer_id, action_id)
        .map_err(|error| std::io::Error::other(error.to_string()))?;
    Ok(stored.map(stored_to_wire))
}

fn projection_text(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
) -> std::io::Result<(u64, String)> {
    let host = host.lock().expect("host lock");
    let observer = host
        .runtime
        .get_observer(observer_id)
        .map_err(|error| std::io::Error::other(error.to_string()))?
        .ok_or_else(|| std::io::Error::other("observer missing"))?;
    let state = host
        .runtime
        .state()
        .ok_or_else(|| std::io::Error::other("world missing"))?;
    let mut text = state.project_for_lens(&observer.lens);
    if let Some(body) = state.primary_entity() {
        if let Some(projection) = host
            .runtime
            .project_reputation("builders_guild", body.id)
        {
            let _ = write!(
                text,
                "\nguild:{} stance={:?} policy_v{} evidence={}",
                projection.context,
                projection.stance,
                projection.policy_version,
                projection.evidence_event_ids.len()
            );
        }
    }
    // Private notes are intentionally omitted from public projections.
    Ok((state.revision.get(), text))
}

fn current_revision(host: &Mutex<WorldHost>) -> Option<u64> {
    let host = host.lock().expect("host lock");
    host.runtime.state().map(|state| state.revision.get())
}

fn send_projection_snapshot(
    writer: &mut TcpStream,
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
) -> std::io::Result<()> {
    let (revision, text) = projection_text(host, observer_id)?;
    send(
        writer,
        &ServerMessage::ProjectionSnapshot {
            observer_id: observer_id.get(),
            revision,
            text,
        },
    )
}

fn send_projection_update(
    writer: &mut TcpStream,
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    from_revision: u64,
) -> std::io::Result<()> {
    let (to_revision, text) = projection_text(host, observer_id)?;
    if from_revision == 0 || to_revision <= from_revision {
        return send(
            writer,
            &ServerMessage::ProjectionSnapshot {
                observer_id: observer_id.get(),
                revision: to_revision,
                text,
            },
        );
    }
    send(
        writer,
        &ServerMessage::ProjectionDelta {
            observer_id: observer_id.get(),
            from_revision,
            to_revision,
            text,
        },
    )
}

fn stored_to_wire(outcome: StoredActionOutcome) -> ActionOutcome {
    match outcome {
        StoredActionOutcome::Accepted => ActionOutcome::Accepted,
        StoredActionOutcome::Duplicate => ActionOutcome::Duplicate,
        StoredActionOutcome::Rejected { reason } => ActionOutcome::Rejected { reason },
    }
}

fn wire_to_stored(outcome: &ActionOutcome) -> StoredActionOutcome {
    match outcome {
        ActionOutcome::Accepted => StoredActionOutcome::Accepted,
        ActionOutcome::Duplicate => StoredActionOutcome::Duplicate,
        ActionOutcome::Rejected { reason } => StoredActionOutcome::Rejected {
            reason: reason.clone(),
        },
    }
}

fn send(writer: &mut TcpStream, message: &ServerMessage) -> std::io::Result<()> {
    let line = encode_line(message).map_err(std::io::Error::other)?;
    writer.write_all(line.as_bytes())?;
    writer.flush()
}

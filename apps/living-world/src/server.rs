//! TCP World server exposing EARST only through observer protocol messages.

use std::collections::HashSet;
use std::env;
use std::fmt::Write as _;
use std::io::{BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use living_world::{AgentController, AgentRoster};
use nexus_core::{AccountId, EntityId, ObserverId, PlayerId, Revision};
use nexus_domain::{Action, CatchUpPolicy, EntityKind, Lens};
use nexus_protocol::{
    ActionOutcome, ClientAction, ClientMessage, DEFAULT_MAX_FRAME_BYTES, PROTOCOL_NAME,
    PROTOCOL_VERSION, ProtocolError, QueryResultBody, ServerMessage, SessionCredential,
    SessionRole, decode_line, encode_line, read_limited_line_buf,
};
use nexus_runtime::{ActionResult, PendingClientAction, Runtime, StoredActionOutcome};
use sha2::{Digest, Sha256};
use tracing::{info, warn};

use crate::creature_controller::CreatureController;

/// Boots or restores a durable playable World and accepts Client connections forever.
pub fn serve(bind: &str, data_dir: &str) -> std::io::Result<()> {
    validate_bind(bind)?;
    let max_sessions = usize::try_from(env_u64("NEXUS_MAX_SESSIONS", 32)).unwrap_or(32);
    let max_frame_bytes = usize::try_from(env_u64(
        "NEXUS_MAX_FRAME_BYTES",
        u64::try_from(DEFAULT_MAX_FRAME_BYTES).unwrap_or(65_536),
    ))
    .unwrap_or(DEFAULT_MAX_FRAME_BYTES);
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
        .ensure_harvestable_trees(Runtime::forest_tree_target())
        .map_err(|error| std::io::Error::other(error.to_string()))?;
    runtime
        .ensure_builders_guild_policy()
        .map_err(|error| std::io::Error::other(error.to_string()))?;
    runtime
        .ensure_village_trader()
        .map_err(|error| std::io::Error::other(error.to_string()))?;
    runtime
        .ensure_forest_creature()
        .map_err(|error| std::io::Error::other(error.to_string()))?;
    runtime
        .ensure_named_traveler("gatherer")
        .map_err(|error| std::io::Error::other(error.to_string()))?;
    runtime
        .ensure_named_traveler("builder")
        .map_err(|error| std::io::Error::other(error.to_string()))?;
    log_world_ready(&runtime);
    let agents_enabled = agents_enabled_from_env();
    info!(agents_enabled, "deterministic Agent Controllers");
    let roster = agent_roster_from_runtime(&runtime);
    let state = Arc::new(Mutex::new(WorldHost {
        runtime,
        active_players: HashSet::new(),
        open_connections: 0,
        refused_connections: 0,
        max_sessions,
        max_frame_bytes,
        creatures: CreatureController::default(),
        agents: AgentController::with_roster(roster),
        agents_enabled,
        external_ai_observer: env_flag("NEXUS_EXTERNAL_AI_OBSERVER", false),
        external_ai_controller: env_flag("NEXUS_EXTERNAL_AI_CONTROLLER", false),
    }));
    spawn_world_ticker(Arc::clone(&state));
    let listener = TcpListener::bind(bind)?;
    info!(%bind, max_sessions, max_frame_bytes, "Living World listening for Clients");
    info!("connect with: cargo run -p nexus-cli");
    info!("local-only alpha: do not expose this TCP port to the public internet");

    let mut next_session_id = 1_u64;
    for connection in listener.incoming() {
        match connection {
            Ok(stream) => {
                let session_id = next_session_id;
                next_session_id += 1;
                let state = Arc::clone(&state);
                {
                    let mut host = state.lock().expect("host lock");
                    if host.open_connections >= host.max_sessions {
                        host.refused_connections += 1;
                        warn!(
                            refused = host.refused_connections,
                            max_sessions = host.max_sessions,
                            "refused connection: session limit"
                        );
                        let _ = stream.shutdown(std::net::Shutdown::Both);
                        continue;
                    }
                    host.open_connections += 1;
                }
                thread::spawn(move || {
                    if let Err(error) = handle_client(stream, &state, session_id) {
                        warn!(%session_id, %error, "client session ended with error");
                    }
                    let mut host = state.lock().expect("host lock");
                    host.open_connections = host.open_connections.saturating_sub(1);
                });
            }
            Err(error) => warn!(%error, "failed to accept client"),
        }
    }
    Ok(())
}

fn validate_bind(bind: &str) -> std::io::Result<()> {
    let addr: std::net::SocketAddr = bind
        .parse()
        .map_err(|error| std::io::Error::other(format!("invalid NEXUS_BIND: {error}")))?;
    if addr.ip().is_loopback() {
        return Ok(());
    }
    if env_flag("NEXUS_ALLOW_INSECURE_REMOTE", false) {
        warn!(
            %bind,
            "NEXUS_ALLOW_INSECURE_REMOTE=1: binding non-loopback without TLS — local tests only, never production"
        );
        return Ok(());
    }
    Err(std::io::Error::other(format!(
        "refusing non-loopback bind {bind}; use 127.0.0.1 or set NEXUS_ALLOW_INSECURE_REMOTE=1 for local tests only"
    )))
}

fn env_u64(name: &str, default: u64) -> u64 {
    env::var(name)
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

struct WorldHost {
    runtime: Runtime,
    /// Players with an open Session on this process (not durable).
    active_players: HashSet<PlayerId>,
    /// Open TCP connections currently handled.
    open_connections: usize,
    /// Connections refused due to `max_sessions`.
    refused_connections: u64,
    /// Maximum concurrent TCP sessions.
    max_sessions: usize,
    /// Maximum JSON frame size in bytes.
    max_frame_bytes: usize,
    /// Ephemeral Creature Controllers (not durable).
    creatures: CreatureController,
    /// Ephemeral deterministic Agent Controllers (Horizon IV).
    agents: AgentController,
    /// When false, Agent Controllers do not step (`NEXUS_AGENTS=0`).
    agents_enabled: bool,
    /// Accept external `ai-observer:` Clients (query-only).
    external_ai_observer: bool,
    /// Accept external `ai-controller:` Clients (allowlisted Actions).
    external_ai_controller: bool,
}

fn agents_enabled_from_env() -> bool {
    env_flag("NEXUS_AGENTS", true)
}

fn agent_roster_from_runtime(runtime: &Runtime) -> AgentRoster {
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

fn env_flag(name: &str, default: bool) -> bool {
    match env::var(name) {
        Ok(value) => !matches!(value.as_str(), "0" | "false" | "FALSE" | "off" | "OFF"),
        Err(_) => default,
    }
}

struct SessionContext {
    open: bool,
    role: Option<SessionRole>,
    observer_id: Option<ObserverId>,
    player_id: Option<PlayerId>,
    subscription_cursor: Option<u64>,
    client_name: String,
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
                    tracing::debug!(world_time = time, "world time advanced");
                    let every = snapshot_every_commits();
                    match host.runtime.maybe_create_periodic_snapshot(every) {
                        Ok(Some(snapshot_id)) => {
                            info!(snapshot_id = snapshot_id.get(), "periodic snapshot saved");
                        }
                        Ok(None) => {}
                        Err(error) => warn!(%error, "periodic snapshot failed"),
                    }
                }
                Ok(_) => {}
                Err(error) => warn!(%error, "world tick failed"),
            }
            let active = host.active_players.clone();
            let mut creatures = std::mem::take(&mut host.creatures);
            creatures.step(&mut host.runtime, &active);
            host.creatures = creatures;
            if host.agents_enabled {
                let mut agents = std::mem::take(&mut host.agents);
                agents.step(&mut host.runtime, &active);
                host.agents = agents;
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
    let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));

    let mut writer = stream.try_clone()?;
    let mut reader = BufReader::new(stream);
    let max_frame_bytes = host.lock().expect("host lock").max_frame_bytes;
    let mut session = SessionContext {
        open: false,
        role: None,
        observer_id: None,
        player_id: None,
        subscription_cursor: None,
        client_name: String::new(),
    };

    loop {
        let line = match read_limited_line_buf(&mut reader, max_frame_bytes) {
            Ok(Some(line)) => line,
            Ok(None) | Err(ProtocolError::Io | ProtocolError::InvalidPayload) => break,
            Err(ProtocolError::FrameTooLarge) => {
                warn!(%session_id, max_frame_bytes, "closing client: frame too large");
                let _ = send(
                    &mut writer,
                    &ServerMessage::Error {
                        message: "frame exceeds maximum size".into(),
                    },
                );
                break;
            }
            Err(ProtocolError::InvalidUtf8) => {
                let _ = send(
                    &mut writer,
                    &ServerMessage::Error {
                        message: "invalid protocol payload".into(),
                    },
                );
                continue;
            }
        };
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

    if let Some(player_id) = session.player_id {
        let mut host = host.lock().expect("host lock");
        host.active_players.remove(&player_id);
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

fn reject_role_gate(host: &Mutex<WorldHost>, role: SessionRole) -> Option<String> {
    let host = host.lock().expect("host lock");
    match role {
        SessionRole::Observer if !host.external_ai_observer => {
            // Pure observers are always allowed for local demos; the env flag only
            // gates the dedicated AI observer stub naming is no longer auth.
            // Keep flag meaning: when explicitly using Controller/AI features.
            // Observer role itself is open.
            None
        }
        SessionRole::Controller if !host.external_ai_controller => {
            Some("external controller disabled (set NEXUS_EXTERNAL_AI_CONTROLLER=1)".into())
        }
        _ => None,
    }
}

fn reject_controller_action(role: Option<SessionRole>, action: &ClientAction) -> Option<String> {
    if role != Some(SessionRole::Controller) {
        return None;
    }
    if external_ai_controller_allowed(action) {
        None
    } else {
        Some("controller Action not in allowlist".into())
    }
}

struct OpenedSession {
    observer_id: ObserverId,
    player_id: Option<PlayerId>,
    resume_token: Option<String>,
}

fn open_session_by_role(
    host: &Mutex<WorldHost>,
    client_name: &str,
    role: SessionRole,
    credential: SessionCredential,
) -> std::io::Result<OpenedSession> {
    match role {
        SessionRole::Player => open_player_session(host, client_name, credential),
        SessionRole::Observer => open_observer_session(host, client_name, credential),
        SessionRole::Controller => open_controller_session(host, client_name, credential),
    }
}

fn open_player_session(
    host: &Mutex<WorldHost>,
    client_name: &str,
    credential: SessionCredential,
) -> std::io::Result<OpenedSession> {
    match credential {
        SessionCredential::New => {
            let player = create_player(host, client_name)?;
            {
                let mut host = host.lock().expect("host lock");
                if host.active_players.contains(&player) {
                    return Err(std::io::Error::other("session_already_active"));
                }
                host.active_players.insert(player);
            }
            let body_name = controlled_body_name(host, player);
            let observer = create_observer(host, client_name, &body_name)?;
            let token =
                mint_and_store_credential(host, "player", player.get(), Some(observer.get()))?;
            Ok(OpenedSession {
                observer_id: observer,
                player_id: Some(player),
                resume_token: Some(token),
            })
        }
        SessionCredential::Resume {
            subject_id,
            observer_id,
            token,
        } => {
            if !verify_credential(host, "player", subject_id, observer_id, &token)? {
                return Err(std::io::Error::other("credential_invalid"));
            }
            let player = PlayerId::new(subject_id);
            {
                let mut host = host.lock().expect("host lock");
                let Some(state) = host.runtime.state() else {
                    return Err(std::io::Error::other("credential_invalid"));
                };
                if !state.players.contains_key(&player) {
                    return Err(std::io::Error::other("credential_invalid"));
                }
                if host.active_players.contains(&player) {
                    return Err(std::io::Error::other("session_already_active"));
                }
                ensure_playable_control(&mut host, player)?;
                host.active_players.insert(player);
            }
            let observer = resume_or_create_observer(host, client_name, player, observer_id)?;
            Ok(OpenedSession {
                observer_id: observer,
                player_id: Some(player),
                resume_token: None,
            })
        }
    }
}

fn open_observer_session(
    host: &Mutex<WorldHost>,
    client_name: &str,
    credential: SessionCredential,
) -> std::io::Result<OpenedSession> {
    match credential {
        SessionCredential::New => {
            // Embodied traveler Lens for overview; no control grant, no Player.
            let observer = create_observer(host, client_name, "traveler")?;
            let token = mint_and_store_credential(host, "observer", observer.get(), None)?;
            Ok(OpenedSession {
                observer_id: observer,
                player_id: None,
                resume_token: Some(token),
            })
        }
        SessionCredential::Resume {
            subject_id,
            observer_id,
            token,
        } => {
            let observer_raw = observer_id.unwrap_or(subject_id);
            if !verify_credential(host, "observer", subject_id, Some(observer_raw), &token)?
                && !verify_credential(host, "observer", subject_id, None, &token)?
            {
                return Err(std::io::Error::other("credential_invalid"));
            }
            let observer_id = ObserverId::new(subject_id);
            let host = host.lock().expect("host lock");
            if host
                .runtime
                .get_observer(observer_id)
                .map_err(|error| std::io::Error::other(error.to_string()))?
                .is_none()
            {
                return Err(std::io::Error::other("credential_invalid"));
            }
            Ok(OpenedSession {
                observer_id,
                player_id: None,
                resume_token: None,
            })
        }
    }
}

fn open_controller_session(
    host: &Mutex<WorldHost>,
    client_name: &str,
    credential: SessionCredential,
) -> std::io::Result<OpenedSession> {
    match credential {
        SessionCredential::New => {
            let player = create_player(host, client_name)?;
            {
                let host = host.lock().expect("host lock");
                if host.active_players.contains(&player) {
                    return Err(std::io::Error::other("session_already_active"));
                }
                // Controllers do not occupy active_players (ADR-0003 table).
            }
            let body_name = controlled_body_name(host, player);
            let observer = create_observer(host, client_name, &body_name)?;
            let token =
                mint_and_store_credential(host, "controller", player.get(), Some(observer.get()))?;
            Ok(OpenedSession {
                observer_id: observer,
                player_id: Some(player),
                resume_token: Some(token),
            })
        }
        SessionCredential::Resume {
            subject_id,
            observer_id,
            token,
        } => {
            if !verify_credential(host, "controller", subject_id, observer_id, &token)? {
                return Err(std::io::Error::other("credential_invalid"));
            }
            let player = PlayerId::new(subject_id);
            {
                let mut host = host.lock().expect("host lock");
                let Some(state) = host.runtime.state() else {
                    return Err(std::io::Error::other("credential_invalid"));
                };
                if !state.players.contains_key(&player) {
                    return Err(std::io::Error::other("credential_invalid"));
                }
                ensure_playable_control(&mut host, player)?;
            }
            let observer = resume_or_create_observer(host, client_name, player, observer_id)?;
            Ok(OpenedSession {
                observer_id: observer,
                player_id: Some(player),
                resume_token: None,
            })
        }
    }
}

fn create_player(host: &Mutex<WorldHost>, client_name: &str) -> std::io::Result<PlayerId> {
    let mut host = host.lock().expect("host lock");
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

    ensure_playable_control(&mut host, player_id)?;
    Ok(player_id)
}

fn create_observer(
    host: &Mutex<WorldHost>,
    client_name: &str,
    body_name: &str,
) -> std::io::Result<ObserverId> {
    let mut host = host.lock().expect("host lock");
    host.runtime
        .create_observer(client_name, &Lens::embodied(body_name))
        .map_err(|error| std::io::Error::other(error.to_string()))
}

fn resume_or_create_observer(
    host: &Mutex<WorldHost>,
    client_name: &str,
    player: PlayerId,
    observer_id: Option<u64>,
) -> std::io::Result<ObserverId> {
    if let Some(raw) = observer_id {
        let observer_id = ObserverId::new(raw);
        let host = host.lock().expect("host lock");
        if host
            .runtime
            .get_observer(observer_id)
            .map_err(|error| std::io::Error::other(error.to_string()))?
            .is_none()
        {
            return Err(std::io::Error::other("credential_invalid"));
        }
        return Ok(observer_id);
    }
    let body_name = controlled_body_name(host, player);
    create_observer(host, client_name, &body_name)
}

fn mint_and_store_credential(
    host: &Mutex<WorldHost>,
    role: &str,
    subject_id: u64,
    observer_id: Option<u64>,
) -> std::io::Result<String> {
    let mut bytes = [0_u8; 32];
    getrandom::fill(&mut bytes).map_err(|error| std::io::Error::other(error.to_string()))?;
    let token = hex::encode(bytes);
    let hash = Sha256::digest(token.as_bytes());
    let mut host = host.lock().expect("host lock");
    host.runtime
        .create_session_credential(role, subject_id, observer_id, hash.as_slice())
        .map_err(|error| std::io::Error::other(error.to_string()))?;
    Ok(token)
}

fn verify_credential(
    host: &Mutex<WorldHost>,
    role: &str,
    subject_id: u64,
    observer_id: Option<u64>,
    token: &str,
) -> std::io::Result<bool> {
    let hash = Sha256::digest(token.as_bytes());
    let host = host.lock().expect("host lock");
    host.runtime
        .verify_session_credential(role, subject_id, observer_id, hash.as_slice())
        .map_err(|error| std::io::Error::other(error.to_string()))
}

fn external_ai_controller_allowed(action: &ClientAction) -> bool {
    matches!(
        action,
        ClientAction::Move { .. }
            | ClientAction::HarvestTree { .. }
            | ClientAction::LearnShelterRecipe
            | ClientAction::StartBuildShelter
            | ClientAction::CreateBarterOffer
            | ClientAction::AcceptOffer { .. }
            | ClientAction::TeachShelterRecipe { .. }
            | ClientAction::ObserveShelterBuild
    )
}

/// Ensures a durable Traveler body for a Session Player (`traveler-<player_id>`).
///
/// Legacy seed bodies `traveler` / `trader` remain NPCs and are never reclaimed.
fn ensure_playable_control(host: &mut WorldHost, player_id: PlayerId) -> std::io::Result<()> {
    {
        let Some(state) = host.runtime.state() else {
            return Ok(());
        };
        if !state.entities_controlled_by(player_id).is_empty() {
            return Ok(());
        }
    }

    let body_name = format!("traveler-{}", player_id.get());
    let existing = {
        let Some(state) = host.runtime.state() else {
            return Err(std::io::Error::other("world missing"));
        };
        state.entities.values().find_map(|entity| {
            (entity.kind == EntityKind::Traveler && entity.name == body_name).then_some(entity.id)
        })
    };

    let entity_id = if let Some(entity_id) = existing {
        let holder = {
            let state = host.runtime.state().expect("world");
            state
                .controls
                .values()
                .find(|grant| grant.entity_id == entity_id)
                .map(|grant| grant.player_id)
        };
        if let Some(holder) = holder {
            if holder != player_id {
                return Err(std::io::Error::other(
                    "player body is bound to a different Player",
                ));
            }
            return Ok(());
        }
        entity_id
    } else {
        let action_id = host.runtime.next_action_id();
        match host.runtime.submit(Action::CreateEntity {
            action_id,
            name: body_name.clone(),
        }) {
            Ok(ActionResult::Accepted(_) | ActionResult::Duplicate(_)) => {}
            Ok(ActionResult::Rejected { reason }) => {
                return Err(std::io::Error::other(reason));
            }
            Err(error) => return Err(std::io::Error::other(error.to_string())),
        }
        host.runtime
            .state()
            .and_then(|state| {
                state.entities.values().find_map(|entity| {
                    (entity.kind == EntityKind::Traveler && entity.name == body_name)
                        .then_some(entity.id)
                })
            })
            .ok_or_else(|| std::io::Error::other("failed to create player body"))?
    };

    grant_control(host, player_id, entity_id)
}

fn grant_control(
    host: &mut WorldHost,
    player_id: PlayerId,
    entity_id: EntityId,
) -> std::io::Result<()> {
    let action_id = host.runtime.next_action_id();
    match host.runtime.submit(Action::GrantEntityControl {
        action_id,
        player_id,
        entity_id,
    }) {
        Ok(ActionResult::Accepted(_) | ActionResult::Duplicate(_)) => Ok(()),
        Ok(ActionResult::Rejected { reason }) => Err(std::io::Error::other(reason)),
        Err(error) => Err(std::io::Error::other(error.to_string())),
    }
}

fn controlled_body_name(host: &Mutex<WorldHost>, player_id: PlayerId) -> String {
    let host = host.lock().expect("host lock");
    let Some(state) = host.runtime.state() else {
        return "traveler".into();
    };
    controlled_entity(state, player_id)
        .and_then(|entity_id| state.entities.get(&entity_id))
        .map_or_else(|| "traveler".into(), |entity| entity.name.clone())
}

fn log_world_ready(runtime: &Runtime) {
    let Some(state) = runtime.state() else {
        warn!("world missing after bootstrap");
        return;
    };
    let trees = state
        .entities
        .values()
        .filter(|entity| entity.kind == EntityKind::Tree)
        .count();
    let travelers = state
        .entities
        .values()
        .filter(|entity| entity.kind == EntityKind::Traveler)
        .count();
    let creatures = state
        .entities
        .values()
        .filter(|entity| entity.kind == EntityKind::Creature)
        .count();
    let guild = state.reputation_policies.contains_key("builders_guild");
    info!(
        world = %state.metadata.name,
        revision = state.revision.get(),
        world_time = state.clock.time.get(),
        travelers,
        trees,
        creatures,
        builders_guild = guild,
        "playable World ready (village ↔ forest)"
    );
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
    payload_hash: [u8; 32],
    to_boundary: &str,
    expected_revision: u64,
) -> ActionOutcome {
    let mut host = host.lock().expect("host lock");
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

fn snapshot_every_commits() -> u64 {
    env::var("NEXUS_SNAPSHOT_EVERY")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(50)
}

fn submit_harvest_tree(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
    payload_hash: [u8; 32],
    requested_tree_id: Option<u64>,
) -> ActionOutcome {
    let mut host = host.lock().expect("host lock");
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

fn submit_cancel_harvest(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
    payload_hash: [u8; 32],
) -> ActionOutcome {
    let mut host = host.lock().expect("host lock");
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

fn submit_learn_recipe(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
    payload_hash: [u8; 32],
) -> ActionOutcome {
    let mut host = host.lock().expect("host lock");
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

fn submit_start_build(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
    payload_hash: [u8; 32],
) -> ActionOutcome {
    let mut host = host.lock().expect("host lock");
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

fn submit_cancel_craft(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
    payload_hash: [u8; 32],
) -> ActionOutcome {
    let mut host = host.lock().expect("host lock");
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

fn submit_teach(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
    payload_hash: [u8; 32],
    learner_id: u64,
) -> ActionOutcome {
    let mut host = host.lock().expect("host lock");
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

fn submit_observe(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
    payload_hash: [u8; 32],
) -> ActionOutcome {
    let mut host = host.lock().expect("host lock");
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

fn submit_create_offer(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
    payload_hash: [u8; 32],
) -> ActionOutcome {
    let mut host = host.lock().expect("host lock");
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

fn submit_accept_offer(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
    payload_hash: [u8; 32],
    offer_id: u64,
    deferred: bool,
) -> ActionOutcome {
    let mut host = host.lock().expect("host lock");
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

fn submit_cancel_offer(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
    payload_hash: [u8; 32],
    offer_id: u64,
) -> ActionOutcome {
    let mut host = host.lock().expect("host lock");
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

fn submit_repay_debt(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
    payload_hash: [u8; 32],
    debt_id: u64,
) -> ActionOutcome {
    let mut host = host.lock().expect("host lock");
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

fn submit_attack(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
    payload_hash: [u8; 32],
    target_id: u64,
) -> ActionOutcome {
    let mut host = host.lock().expect("host lock");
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

fn submit_revoke_control(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    player_id: PlayerId,
    client_action_id: u64,
    payload_hash: [u8; 32],
) -> ActionOutcome {
    let mut host = host.lock().expect("host lock");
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

fn lookup_client_outcome(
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

fn submit_client_action(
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

fn hash_client_action(action: &ClientAction) -> [u8; 32] {
    let encoded = serde_json::to_vec(action).unwrap_or_default();
    let digest = Sha256::digest(encoded);
    let mut out = [0_u8; 32];
    out.copy_from_slice(&digest);
    out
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
    let mut text = state.project_for_lens_with_presence(&observer.lens, &host.active_players);
    if let Some(body) = state.primary_entity() {
        if let Some(projection) = host.runtime.project_reputation("builders_guild", body.id) {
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

fn send(writer: &mut TcpStream, message: &ServerMessage) -> std::io::Result<()> {
    let line = encode_line(message).map_err(std::io::Error::other)?;
    writer.write_all(line.as_bytes())?;
    writer.flush()
}

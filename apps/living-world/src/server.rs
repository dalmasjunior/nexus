//! TCP World server exposing EARST only through protocol messages.

use std::collections::HashMap;
use std::env;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use nexus_core::Revision;
use nexus_domain::{Action, CatchUpPolicy};
use nexus_protocol::{
    ActionOutcome, ClientMessage, PROTOCOL_NAME, PROTOCOL_VERSION, ServerMessage, decode_line,
    encode_line,
};
use nexus_runtime::{ActionResult, Runtime};
use tracing::{info, warn};

/// Boots or restores a durable playable World and accepts Client connections forever.
pub fn serve(bind: &str, data_dir: &str) -> std::io::Result<()> {
    let journal_path = std::path::Path::new(data_dir).join("events.sqlite");
    info!(path = %journal_path.display(), "opening durable event journal");
    let catch_up = CatchUpPolicy::from_env();
    info!(?catch_up, "downtime catch-up policy");
    let runtime = Runtime::open_or_bootstrap_sqlite_with_catch_up(
        &journal_path,
        "living-world",
        "traveler",
        catch_up,
    )
    .map_err(|error| std::io::Error::other(error.to_string()))?;
    let state = Arc::new(Mutex::new(WorldHost {
        runtime,
        client_actions: HashMap::new(),
    }));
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
    /// Idempotency for Client-scoped Action identities: (session, client_action_id).
    client_actions: HashMap<(u64, u64), ActionOutcome>,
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
    let mut session_open = false;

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

        if dispatch(&mut writer, host, session_id, &mut session_open, request)? {
            break;
        }
    }

    info!(%session_id, "client disconnected");
    Ok(())
}

/// Handles one Client message. Returns `true` when the Session should end.
fn dispatch(
    writer: &mut TcpStream,
    host: &Mutex<WorldHost>,
    session_id: u64,
    session_open: &mut bool,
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
        ClientMessage::SessionOpen { client_name } => {
            *session_open = true;
            info!(%session_id, %client_name, "session opened");
            send(writer, &ServerMessage::SessionOpened { session_id })?;
            send_projection(writer, host)?;
        }
        ClientMessage::QueryLook => {
            require_session(writer, *session_open)?;
            if *session_open {
                send_projection(writer, host)?;
            }
        }
        ClientMessage::ActionMove {
            action_id,
            to_boundary,
            expected_revision,
        } => {
            require_session(writer, *session_open)?;
            if !*session_open {
                return Ok(false);
            }
            let outcome = submit_move(host, session_id, action_id, &to_boundary, expected_revision);
            send(
                writer,
                &ServerMessage::ActionResult {
                    action_id,
                    outcome: outcome.clone(),
                },
            )?;
            if matches!(outcome, ActionOutcome::Accepted | ActionOutcome::Duplicate) {
                send_projection(writer, host)?;
            }
        }
        ClientMessage::SessionClose => {
            info!(%session_id, "session closed by client");
            return Ok(true);
        }
    }
    Ok(false)
}

fn require_session(writer: &mut TcpStream, session_open: bool) -> std::io::Result<()> {
    if session_open {
        return Ok(());
    }
    send(
        writer,
        &ServerMessage::Error {
            message: "session not open".into(),
        },
    )
}

fn submit_move(
    host: &Mutex<WorldHost>,
    session_id: u64,
    client_action_id: u64,
    to_boundary: &str,
    expected_revision: u64,
) -> ActionOutcome {
    let mut host = host.lock().expect("host lock");
    let key = (session_id, client_action_id);
    if let Some(existing) = host.client_actions.get(&key) {
        return existing.clone();
    }

    let (entity_id, to_boundary_id) = {
        let Some(state) = host.runtime.state() else {
            return ActionOutcome::Rejected {
                reason: "world does not exist".into(),
            };
        };
        let Some(entity) = state.primary_entity() else {
            return ActionOutcome::Rejected {
                reason: "no controllable entity".into(),
            };
        };
        let Some(boundary) = state.boundary_by_name(to_boundary) else {
            return ActionOutcome::Rejected {
                reason: "destination boundary does not exist".into(),
            };
        };
        (entity.id, boundary.id)
    };

    let action = Action::MoveEntity {
        action_id: host.runtime.next_action_id(),
        entity_id,
        to_boundary_id,
        expected_revision: Revision::new(expected_revision),
    };

    let outcome = match host.runtime.submit(action) {
        Ok(ActionResult::Accepted(_)) => ActionOutcome::Accepted,
        Ok(ActionResult::Duplicate(_)) => ActionOutcome::Duplicate,
        Ok(ActionResult::Rejected { reason }) => ActionOutcome::Rejected { reason },
        Err(error) => ActionOutcome::Rejected {
            reason: error.to_string(),
        },
    };
    host.client_actions.insert(key, outcome.clone());
    outcome
}

fn send_projection(writer: &mut TcpStream, host: &Mutex<WorldHost>) -> std::io::Result<()> {
    let host = host.lock().expect("host lock");
    let state = host.runtime.state().expect("world state");
    send(
        writer,
        &ServerMessage::ProjectionSnapshot {
            revision: state.revision.get(),
            text: state.project_text(),
        },
    )
}

fn send(writer: &mut TcpStream, message: &ServerMessage) -> std::io::Result<()> {
    let line = encode_line(message).map_err(std::io::Error::other)?;
    writer.write_all(line.as_bytes())?;
    writer.flush()
}

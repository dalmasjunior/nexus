//! TCP listen/accept, frame limits, and wire send/receive.

use std::collections::HashSet;
use std::io::BufReader;
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use nexus_domain::CatchUpPolicy;
use nexus_protocol::{
    ClientMessage, ProtocolError, ServerMessage, decode_line, read_limited_line_buf,
};
use tracing::{info, warn};

use crate::agent_controller::AgentController;
use crate::bootstrap::bootstrap_living_world;
use crate::config::{HostConfig, validate_bind};
use crate::creature_controller::CreatureController;
use crate::dispatch::dispatch;
use crate::host::{WorldHost, lock_host, spawn_world_ticker};
use crate::session::SessionContext;
use crate::wire::send;

/// Boots or restores a durable playable World and accepts Client connections forever.
pub fn serve(bind: &str, data_dir: &str) -> std::io::Result<()> {
    validate_bind(bind)?;
    let config = HostConfig::from_env();
    let journal_path = std::path::Path::new(data_dir).join("events.sqlite");
    info!(path = %journal_path.display(), "opening durable event journal");
    let catch_up = CatchUpPolicy::from_env();
    info!(?catch_up, "downtime catch-up policy");
    let (runtime, report, roster) =
        bootstrap_living_world(&journal_path, catch_up).map_err(std::io::Error::other)?;
    info!(?report, "bootstrap complete");
    let data_dir_abs = std::fs::canonicalize(data_dir).unwrap_or_else(|_| data_dir.into());
    let (world_name, world_id, topology) = runtime.state().map_or_else(
        || ("unknown".into(), 0_u64, "unknown".into()),
        |state| {
            let topology = state
                .boundaries
                .values()
                .map(|boundary| boundary.name.as_str())
                .collect::<Vec<_>>()
                .join(",");
            (
                state.metadata.name.clone(),
                state.metadata.id.get(),
                if topology.is_empty() {
                    "none".into()
                } else {
                    topology
                },
            )
        },
    );
    info!(
        world_name = %world_name,
        world_id,
        topology = %topology,
        data_dir = %data_dir_abs.display(),
        %bind,
        protocol_version = nexus_protocol::PROTOCOL_VERSION,
        agents_enabled = config.agents_enabled,
        "Living World startup summary"
    );
    info!(
        agents_enabled = config.agents_enabled,
        "deterministic Agent Controllers"
    );
    let state = Arc::new(Mutex::new(WorldHost {
        runtime,
        active_players: HashSet::new(),
        open_connections: 0,
        refused_connections: 0,
        max_sessions: config.max_sessions,
        max_frame_bytes: config.max_frame_bytes,
        creatures: CreatureController::default(),
        agents: AgentController::with_roster(roster),
        agents_enabled: config.agents_enabled,
        external_ai_observer: config.external_ai_observer,
        external_ai_controller: config.external_ai_controller,
    }));
    spawn_world_ticker(Arc::clone(&state), &config);
    let listener = TcpListener::bind(bind)?;
    info!(
        %bind,
        max_sessions = config.max_sessions,
        max_frame_bytes = config.max_frame_bytes,
        "Living World listening for Clients"
    );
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
                    let mut host = lock_host(&state);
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
                    let mut host = lock_host(&state);
                    host.open_connections = host.open_connections.saturating_sub(1);
                });
            }
            Err(error) => warn!(%error, "failed to accept client"),
        }
    }
    Ok(())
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
    let max_frame_bytes = lock_host(host).max_frame_bytes;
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
        let mut host = lock_host(host);
        host.active_players.remove(&player_id);
    }
    info!(%session_id, "client disconnected");
    Ok(())
}

//! External AI controller Client stub (M16).
//!
//! Connects as `ai-controller:<name>`. Requires
//! `NEXUS_EXTERNAL_AI_CONTROLLER=1` on the host. Runs a short allowlisted
//! script (Move → look). No LLM provider; never embedded in living-world.

use std::env;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::thread;
use std::time::Duration;

use nexus_protocol::{
    ActionOutcome, ClientAction, ClientMessage, DEFAULT_BIND, PROTOCOL_VERSION, QueryResultBody,
    ServerMessage, decode_line, encode_line,
};
use tracing::{info, warn};

fn main() {
    init_tracing();
    let address = env::args()
        .nth(1)
        .unwrap_or_else(|| DEFAULT_BIND.to_owned());
    let client_name =
        env::var("NEXUS_AI_CLIENT_NAME").unwrap_or_else(|_| "ai-controller:stub".into());

    info!(%address, %client_name, "connecting external AI controller");
    match open_session(&address, &client_name) {
        Ok(mut session) => {
            run_script(&mut session);
            info!("ai-controller stub finished");
        }
        Err(message) => warn!(%message, "host rejected AI controller session"),
    }
}

fn init_tracing() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();
}

struct Session {
    reader: BufReader<TcpStream>,
    writer: TcpStream,
    revision: u64,
}

fn open_session(address: &str, client_name: &str) -> Result<Session, String> {
    let stream = TcpStream::connect(address).map_err(|error| error.to_string())?;
    stream.set_read_timeout(Some(Duration::from_secs(5))).ok();
    let mut writer = stream.try_clone().map_err(|error| error.to_string())?;
    let mut reader = BufReader::new(stream);

    send(
        &mut writer,
        &ClientMessage::Hello {
            protocol_version: PROTOCOL_VERSION,
        },
    );
    match recv(&mut reader) {
        ServerMessage::HelloAck { .. } => {}
        ServerMessage::Error { message } => return Err(message),
        other => return Err(format!("unexpected hello response: {other:?}")),
    }

    send(
        &mut writer,
        &ClientMessage::SessionOpen {
            client_name: client_name.into(),
            role: nexus_protocol::SessionRole::Controller,
            credential: nexus_protocol::SessionCredential::New,
        },
    );
    match recv(&mut reader) {
        ServerMessage::SessionOpened {
            observer_id,
            player_id,
            ..
        } => info!(observer_id, ?player_id, "session opened"),
        ServerMessage::Error { message } => {
            return Err(format!("{message} (is NEXUS_EXTERNAL_AI_CONTROLLER=1?)"));
        }
        other => return Err(format!("unexpected session response: {other:?}")),
    }

    let revision = match recv(&mut reader) {
        ServerMessage::ProjectionSnapshot { revision, text, .. } => {
            info!(revision, bytes = text.len(), "initial projection");
            revision
        }
        other => {
            warn!(?other, "expected projection snapshot");
            0
        }
    };
    Ok(Session {
        reader,
        writer,
        revision,
    })
}

fn run_script(session: &mut Session) {
    send(
        &mut session.writer,
        &ClientMessage::ActionSubmit {
            action_id: 1,
            action: ClientAction::Move {
                to_boundary: "forest".into(),
                expected_revision: session.revision,
            },
        },
    );
    match recv(&mut session.reader) {
        ServerMessage::ActionResult {
            outcome: ActionOutcome::Accepted,
            ..
        } => info!("move accepted"),
        ServerMessage::ActionResult {
            outcome: ActionOutcome::Rejected { reason },
            ..
        } => warn!(%reason, "move rejected"),
        other => warn!(?other, "unexpected action result"),
    }
    drain_pending(&mut session.reader);

    send(
        &mut session.writer,
        &ClientMessage::QueryExecute {
            query_id: 1,
            query: "look".into(),
            action_id: None,
        },
    );
    match recv(&mut session.reader) {
        ServerMessage::QueryResult {
            result: QueryResultBody::Projection { revision, text },
            ..
        } => {
            info!(revision, "look after move");
            println!("--- look r{revision} ---\n{text}");
        }
        other => warn!(?other, "look response"),
    }
}

fn drain_pending(reader: &mut BufReader<TcpStream>) {
    thread::sleep(Duration::from_millis(50));
    let _ = reader.get_ref().set_nonblocking(true);
    let mut drain = String::new();
    while reader.read_line(&mut drain).is_ok() && !drain.is_empty() {
        drain.clear();
    }
    let _ = reader.get_ref().set_nonblocking(false);
}

fn send(writer: &mut TcpStream, message: &ClientMessage) {
    let line = encode_line(message).expect("encode");
    writer.write_all(line.as_bytes()).expect("write");
    writer.flush().expect("flush");
}

fn recv(reader: &mut BufReader<TcpStream>) -> ServerMessage {
    let mut line = String::new();
    reader.read_line(&mut line).expect("read");
    decode_line(line.trim_end()).expect("decode")
}

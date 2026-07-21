//! External AI observer Client stub (M15).
//!
//! Connects to the Living World host as `ai-observer:<name>`. Requires
//! `NEXUS_EXTERNAL_AI_OBSERVER=1` on the host. Never runs inside the host
//! process and never submits Actions. No LLM provider.

use std::env;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::thread;
use std::time::Duration;

use nexus_protocol::{
    ClientMessage, DEFAULT_BIND, PROTOCOL_VERSION, QueryResultBody, ServerMessage, decode_line,
    encode_line,
};
use tracing::{info, warn};

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let address = env::args()
        .nth(1)
        .unwrap_or_else(|| DEFAULT_BIND.to_owned());
    let client_name =
        env::var("NEXUS_AI_CLIENT_NAME").unwrap_or_else(|_| "ai-observer:stub".into());

    info!(%address, %client_name, "connecting external AI observer");
    let stream = TcpStream::connect(&address).expect("connect");
    let mut writer = stream.try_clone().expect("clone");
    let mut reader = BufReader::new(stream);

    send(
        &mut writer,
        &ClientMessage::Hello {
            protocol_version: PROTOCOL_VERSION,
        },
    );
    expect_hello_ack(&mut reader);

    send(
        &mut writer,
        &ClientMessage::SessionOpen {
            client_name: client_name.clone(),
            role: nexus_protocol::SessionRole::Observer,
            credential: nexus_protocol::SessionCredential::New,
        },
    );
    match recv(&mut reader) {
        ServerMessage::SessionOpened {
            observer_id,
            player_id,
            ..
        } => {
            info!(observer_id, ?player_id, "session opened");
            if player_id.is_some() {
                warn!("observer session unexpectedly received a player_id");
            }
        }
        ServerMessage::Error { message } => {
            warn!(%message, "host rejected AI observer session");
            return;
        }
        other => panic!("unexpected session response: {other:?}"),
    }
    // Initial projection snapshot.
    let _ = recv(&mut reader);

    for query_id in 1_u64..=3 {
        send(
            &mut writer,
            &ClientMessage::QueryExecute {
                query_id,
                query: "look".into(),
                action_id: None,
            },
        );
        match recv(&mut reader) {
            ServerMessage::QueryResult {
                result: QueryResultBody::Projection { revision, text },
                ..
            } => {
                info!(revision, bytes = text.len(), "look ok");
                println!("--- look r{revision} ---\n{text}");
            }
            ServerMessage::Error { message } => {
                warn!(%message, "look failed");
                break;
            }
            other => warn!(?other, "unexpected look response"),
        }
        thread::sleep(Duration::from_millis(500));
    }
    info!("ai-observer stub finished");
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

fn expect_hello_ack(reader: &mut BufReader<TcpStream>) {
    match recv(reader) {
        ServerMessage::HelloAck { .. } => {}
        ServerMessage::Error { message } => panic!("hello rejected: {message}"),
        other => panic!("unexpected hello response: {other:?}"),
    }
}

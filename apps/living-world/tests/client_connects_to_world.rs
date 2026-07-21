//! Proves observer protocol and Milestone 8 Player control (nexus-wire v4).

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use nexus_protocol::{
    ActionOutcome, ClientAction, ClientMessage, PROTOCOL_VERSION, QueryResultBody, ServerMessage,
    SessionCredential, SessionRole, decode_line, encode_line,
};

struct Host {
    child: Child,
    address: String,
    data_dir: std::path::PathBuf,
}

impl Drop for Host {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.data_dir);
    }
}

fn spawn_host() -> Host {
    for attempt in 0..16 {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral");
        let address = listener.local_addr().expect("addr").to_string();
        drop(listener);

        let data_dir = std::env::temp_dir().join(format!(
            "nexus-living-world-test-{}-{}-{}",
            std::process::id(),
            attempt,
            address.replace(':', "_")
        ));
        let _ = std::fs::remove_dir_all(&data_dir);

        let mut child = Command::new(env!("CARGO_BIN_EXE_living-world"))
            .env("NEXUS_BIND", &address)
            .env("NEXUS_TICK_MS", "0")
            .env("NEXUS_CATCH_UP", "0")
            .env("NEXUS_DATA_DIR", &data_dir)
            .env("RUST_LOG", "error")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn living-world host");

        if wait_for_port(&address) {
            return Host {
                child,
                address,
                data_dir,
            };
        }
        let _ = child.kill();
        let _ = child.wait();
        let _ = std::fs::remove_dir_all(&data_dir);
    }
    panic!("world host did not open after retries");
}

fn wait_for_port(address: &str) -> bool {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(5) {
        if std::net::TcpStream::connect(address).is_ok() {
            return true;
        }
        thread::sleep(Duration::from_millis(50));
    }
    false
}

struct Wire {
    reader: BufReader<std::net::TcpStream>,
    writer: std::net::TcpStream,
}

impl Wire {
    fn connect(address: &str) -> Self {
        let start = Instant::now();
        let stream = loop {
            match std::net::TcpStream::connect(address) {
                Ok(stream) => break stream,
                Err(error) if start.elapsed() < Duration::from_secs(5) => {
                    thread::sleep(Duration::from_millis(50));
                    let _ = error;
                }
                Err(error) => panic!("connect: {error}"),
            }
        };
        let writer = stream.try_clone().expect("clone");
        Self {
            reader: BufReader::new(stream),
            writer,
        }
    }

    fn send(&mut self, message: &ClientMessage) {
        let line = encode_line(message).expect("encode");
        self.writer.write_all(line.as_bytes()).expect("write");
        self.writer.flush().expect("flush");
    }

    fn recv(&mut self) -> ServerMessage {
        let mut line = String::new();
        self.reader.read_line(&mut line).expect("read");
        decode_line(&line).expect("decode")
    }
}

fn open_player(
    wire: &mut Wire,
    client_name: &str,
    credential: SessionCredential,
) -> (u64, u64, u64, Option<String>) {
    wire.send(&ClientMessage::Hello {
        protocol_version: PROTOCOL_VERSION,
    });
    assert!(matches!(wire.recv(), ServerMessage::HelloAck { .. }));

    wire.send(&ClientMessage::SessionOpen {
        client_name: client_name.into(),
        role: SessionRole::Player,
        credential,
    });
    let response = wire.recv();
    let ServerMessage::SessionOpened {
        observer_id,
        player_id,
        resume_token,
        ..
    } = response
    else {
        panic!("expected session opened, got {response:?}");
    };
    let player_id = player_id.expect("player session has player_id");
    let ServerMessage::ProjectionSnapshot { revision, text, .. } = wire.recv() else {
        panic!("expected initial projection");
    };
    assert!(text.contains("you:") || text.contains("exits:") || text.contains("World"));
    (observer_id, player_id, revision, resume_token)
}

#[test]
fn client_can_look_move_reconnect_and_resolve_action() {
    let host = spawn_host();
    let mut wire = Wire::connect(&host.address);

    let (observer_id, player_id, revision, token) =
        open_player(&mut wire, "test-client", SessionCredential::New);
    assert!(player_id > 0);
    let token = token.expect("new player receives resume token once");

    wire.send(&ClientMessage::ActionSubmit {
        action_id: 1,
        action: ClientAction::Move {
            to_boundary: "forest".into(),
            expected_revision: revision,
        },
    });
    let ServerMessage::ActionResult { outcome, .. } = wire.recv() else {
        panic!("expected action result");
    };
    assert_eq!(outcome, ActionOutcome::Accepted);
    let after_move = wire.recv();
    assert!(matches!(
        after_move,
        ServerMessage::ProjectionDelta { .. } | ServerMessage::ProjectionSnapshot { .. }
    ));

    drop(wire);

    let mut wire = Wire::connect(&host.address);
    let (resumed_observer, resumed_player, resumed_revision, resumed_token) = open_player(
        &mut wire,
        "test-client",
        SessionCredential::Resume {
            subject_id: player_id,
            observer_id: Some(observer_id),
            token,
        },
    );
    assert_eq!(resumed_observer, observer_id);
    assert_eq!(resumed_player, player_id);
    assert!(resumed_token.is_none());

    wire.send(&ClientMessage::SubscriptionCreate {
        subscription_id: 1,
        cursor: Some(resumed_revision),
    });
    assert!(matches!(
        wire.recv(),
        ServerMessage::SubscriptionCreated { .. }
    ));

    wire.send(&ClientMessage::ActionResolve { action_id: 1 });
    let ServerMessage::ActionResult { action_id, outcome } = wire.recv() else {
        panic!("expected resolved action");
    };
    assert_eq!(action_id, 1);
    assert_eq!(outcome, ActionOutcome::Accepted);

    wire.send(&ClientMessage::QueryExecute {
        query_id: 9,
        query: "look".into(),
        action_id: None,
    });
    let ServerMessage::QueryResult {
        query_id,
        result: QueryResultBody::Projection { text, .. },
    } = wire.recv()
    else {
        panic!("expected query result");
    };
    assert_eq!(query_id, 9);
    assert!(text.contains("exits:"));
}

#[test]
fn wrong_token_is_rejected_uniformly() {
    let host = spawn_host();
    let mut wire = Wire::connect(&host.address);
    let (observer_id, player_id, _, token) =
        open_player(&mut wire, "alice", SessionCredential::New);
    assert!(token.is_some());
    wire.send(&ClientMessage::SessionClose);
    drop(wire);

    let mut wire = Wire::connect(&host.address);
    wire.send(&ClientMessage::Hello {
        protocol_version: PROTOCOL_VERSION,
    });
    assert!(matches!(wire.recv(), ServerMessage::HelloAck { .. }));
    wire.send(&ClientMessage::SessionOpen {
        client_name: "alice".into(),
        role: SessionRole::Player,
        credential: SessionCredential::Resume {
            subject_id: player_id,
            observer_id: Some(observer_id),
            token: "00".repeat(32),
        },
    });
    let ServerMessage::Error { message } = wire.recv() else {
        panic!("expected credential error");
    };
    assert_eq!(message, "credential_invalid");
}

#[test]
fn observer_role_does_not_create_player() {
    let host = spawn_host();
    let mut wire = Wire::connect(&host.address);
    wire.send(&ClientMessage::Hello {
        protocol_version: PROTOCOL_VERSION,
    });
    assert!(matches!(wire.recv(), ServerMessage::HelloAck { .. }));
    wire.send(&ClientMessage::SessionOpen {
        client_name: "watcher".into(),
        role: SessionRole::Observer,
        credential: SessionCredential::New,
    });
    let ServerMessage::SessionOpened {
        player_id,
        resume_token,
        ..
    } = wire.recv()
    else {
        panic!("expected session opened");
    };
    assert!(player_id.is_none());
    assert!(resume_token.is_some());
    let _ = wire.recv(); // projection

    wire.send(&ClientMessage::ActionSubmit {
        action_id: 1,
        action: ClientAction::LearnShelterRecipe,
    });
    let ServerMessage::ActionResult { outcome, .. } = wire.recv() else {
        panic!("expected action result");
    };
    assert!(matches!(
        outcome,
        ActionOutcome::Rejected { reason } if reason.contains("observer")
    ));
}

#[test]
fn protocol_v3_hello_is_rejected() {
    let host = spawn_host();
    let mut wire = Wire::connect(&host.address);
    wire.send(&ClientMessage::Hello {
        protocol_version: 3,
    });
    let ServerMessage::Error { message } = wire.recv() else {
        panic!("expected protocol error");
    };
    assert!(message.contains("upgrade") || message.contains("v4") || message.contains('4'));
}

#[test]
fn player_control_survives_reconnect_and_revoke_blocks_move() {
    let host = spawn_host();
    let mut wire = Wire::connect(&host.address);
    let (observer_id, player_id, revision, token) =
        open_player(&mut wire, "alice", SessionCredential::New);
    let token = token.expect("token");

    wire.send(&ClientMessage::ActionSubmit {
        action_id: 1,
        action: ClientAction::Move {
            to_boundary: "forest".into(),
            expected_revision: revision,
        },
    });
    assert!(matches!(
        wire.recv(),
        ServerMessage::ActionResult {
            outcome: ActionOutcome::Accepted,
            ..
        }
    ));
    let _ = wire.recv();

    wire.send(&ClientMessage::SessionClose);
    drop(wire);

    let mut wire = Wire::connect(&host.address);
    let (_, resumed_player, revision, _) = open_player(
        &mut wire,
        "alice",
        SessionCredential::Resume {
            subject_id: player_id,
            observer_id: Some(observer_id),
            token,
        },
    );
    assert_eq!(resumed_player, player_id);

    wire.send(&ClientMessage::ActionSubmit {
        action_id: 2,
        action: ClientAction::Move {
            to_boundary: "village".into(),
            expected_revision: revision,
        },
    });
    assert!(matches!(
        wire.recv(),
        ServerMessage::ActionResult {
            outcome: ActionOutcome::Accepted,
            ..
        }
    ));
    let (ServerMessage::ProjectionDelta {
        text: after_return, ..
    }
    | ServerMessage::ProjectionSnapshot {
        text: after_return, ..
    }) = wire.recv()
    else {
        panic!("expected projection after reconnect move");
    };
    assert!(after_return.contains("traveler") || after_return.contains("you:"));

    wire.send(&ClientMessage::ActionSubmit {
        action_id: 3,
        action: ClientAction::RevokeControl,
    });
    assert!(matches!(
        wire.recv(),
        ServerMessage::ActionResult {
            outcome: ActionOutcome::Accepted,
            ..
        }
    ));
    let after_revoke = match wire.recv() {
        ServerMessage::ProjectionDelta { to_revision, .. }
        | ServerMessage::ProjectionSnapshot {
            revision: to_revision,
            ..
        } => to_revision,
        other => panic!("expected projection after revoke, got {other:?}"),
    };

    wire.send(&ClientMessage::ActionSubmit {
        action_id: 4,
        action: ClientAction::Move {
            to_boundary: "forest".into(),
            expected_revision: after_revoke,
        },
    });
    let ServerMessage::ActionResult { outcome, .. } = wire.recv() else {
        panic!("expected rejected move");
    };
    assert!(matches!(
        outcome,
        ActionOutcome::Rejected { reason } if reason.contains("control")
    ));
}

#[test]
fn second_player_gets_distinct_durable_body() {
    let host = spawn_host();
    let mut alice = Wire::connect(&host.address);
    let (_observer, alice_player, revision, _) =
        open_player(&mut alice, "alice", SessionCredential::New);

    alice.send(&ClientMessage::ActionSubmit {
        action_id: 1,
        action: ClientAction::Move {
            to_boundary: "forest".into(),
            expected_revision: revision,
        },
    });
    assert!(matches!(
        alice.recv(),
        ServerMessage::ActionResult {
            outcome: ActionOutcome::Accepted,
            ..
        }
    ));
    let _ = alice.recv();

    let mut bob = Wire::connect(&host.address);
    let (_observer, bob_player, revision, _) = open_player(&mut bob, "bob", SessionCredential::New);
    assert_ne!(alice_player, bob_player);
    bob.send(&ClientMessage::QueryExecute {
        query_id: 1,
        query: "look".into(),
        action_id: None,
    });
    let ServerMessage::QueryResult { result, .. } = bob.recv() else {
        panic!("expected look result");
    };
    let QueryResultBody::Projection { text, .. } = result else {
        panic!("expected projection body");
    };
    assert!(
        text.contains(&format!("traveler-{bob_player}")) || text.contains("you:"),
        "second Client should embody traveler-{bob_player}, got:\n{text}"
    );

    bob.send(&ClientMessage::ActionSubmit {
        action_id: 1,
        action: ClientAction::Move {
            to_boundary: "forest".into(),
            expected_revision: revision,
        },
    });
    assert!(matches!(
        bob.recv(),
        ServerMessage::ActionResult {
            outcome: ActionOutcome::Accepted,
            ..
        }
    ));
}

#[test]
fn sixteen_players_receive_distinct_bodies() {
    let host = spawn_host();
    let mut players = Vec::new();
    let mut wires = Vec::new();
    for i in 0..16 {
        let mut wire = Wire::connect(&host.address);
        let (observer, player, _, token) =
            open_player(&mut wire, &format!("p{i}"), SessionCredential::New);
        assert!(token.is_some());
        assert!(!players.iter().any(|&(_, p)| p == player));
        players.push((observer, player));
        wires.push(wire);
    }
    assert_eq!(players.len(), 16);
}

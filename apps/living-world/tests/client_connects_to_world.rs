//! Proves observer protocol: connect, act, reconnect, resolve lost responses.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use nexus_protocol::{
    ActionOutcome, ClientAction, ClientMessage, PROTOCOL_VERSION, QueryResultBody, ServerMessage,
    decode_line, encode_line,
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
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral");
    let address = listener.local_addr().expect("addr").to_string();
    drop(listener);

    let data_dir =
        std::env::temp_dir().join(format!("nexus-living-world-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&data_dir);

    let child = Command::new(env!("CARGO_BIN_EXE_living-world"))
        .env("NEXUS_BIND", &address)
        .env("NEXUS_TICK_MS", "0")
        .env("NEXUS_CATCH_UP", "0")
        .env("NEXUS_DATA_DIR", &data_dir)
        .env("RUST_LOG", "error")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn living-world host");

    wait_for_port(&address);
    Host {
        child,
        address,
        data_dir,
    }
}

fn wait_for_port(address: &str) {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(5) {
        if std::net::TcpStream::connect(address).is_ok() {
            return;
        }
        thread::sleep(Duration::from_millis(50));
    }
    panic!("world host did not open {address}");
}

struct Wire {
    reader: BufReader<std::net::TcpStream>,
    writer: std::net::TcpStream,
}

impl Wire {
    fn connect(address: &str) -> Self {
        let stream = std::net::TcpStream::connect(address).expect("connect");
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

#[test]
fn client_can_look_move_reconnect_and_resolve_action() {
    let host = spawn_host();
    let mut wire = Wire::connect(&host.address);

    wire.send(&ClientMessage::Hello {
        protocol_version: PROTOCOL_VERSION,
    });
    assert!(matches!(wire.recv(), ServerMessage::HelloAck { .. }));

    wire.send(&ClientMessage::SessionOpen {
        client_name: "test-client".into(),
        observer_id: None,
    });
    let ServerMessage::SessionOpened { observer_id, .. } = wire.recv() else {
        panic!("expected session opened");
    };
    let ServerMessage::ProjectionSnapshot {
        revision,
        text: first,
        ..
    } = wire.recv()
    else {
        panic!("expected initial projection");
    };
    assert!(first.contains("you:"));
    assert!(first.contains("exits:"));
    assert!(!first.contains("schedules:"));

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

    // Drop connection without SessionClose (lost response / reconnect scenario).
    drop(wire);

    let mut wire = Wire::connect(&host.address);
    wire.send(&ClientMessage::Hello {
        protocol_version: PROTOCOL_VERSION,
    });
    assert!(matches!(wire.recv(), ServerMessage::HelloAck { .. }));
    wire.send(&ClientMessage::SessionOpen {
        client_name: "test-client".into(),
        observer_id: Some(observer_id),
    });
    let ServerMessage::SessionOpened {
        observer_id: resumed,
        ..
    } = wire.recv()
    else {
        panic!("expected resumed session");
    };
    assert_eq!(resumed, observer_id);
    let ServerMessage::ProjectionSnapshot {
        revision: resumed_revision,
        text: resumed_text,
        ..
    } = wire.recv()
    else {
        panic!("expected resumed projection");
    };
    assert!(resumed_text.contains("@ forest") || resumed_text.contains("you: traveler"));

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

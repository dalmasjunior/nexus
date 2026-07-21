//! Canonical alpha demo smoke over the public wire protocol (no Runtime access).

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use nexus_protocol::{
    ActionOutcome, ClientAction, ClientMessage, PROTOCOL_VERSION, ServerMessage,
    SessionCredential, SessionRole, decode_line, encode_line,
};

struct Host {
    child: Child,
    address: String,
}

impl Drop for Host {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn spawn_host(data_dir: &std::path::Path) -> Host {
    for attempt in 0..12 {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let address = listener.local_addr().expect("addr").to_string();
        drop(listener);
        let _ = std::fs::create_dir_all(data_dir);
        let mut child = Command::new(env!("CARGO_BIN_EXE_living-world"))
            .env("NEXUS_BIND", &address)
            .env("NEXUS_TICK_MS", "50")
            .env("NEXUS_CATCH_UP", "0")
            .env("NEXUS_DATA_DIR", data_dir)
            .env("NEXUS_AGENTS", "1")
            .env("RUST_LOG", "error")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn host");
        if wait_for_port(&address) {
            return Host {
                child,
                address,
            };
        }
        let _ = child.kill();
        let _ = child.wait();
        let _ = attempt;
    }
    panic!("host not ready");
}

fn wait_for_port(address: &str) -> bool {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(8) {
        if std::net::TcpStream::connect(address).is_ok() {
            return true;
        }
        thread::sleep(Duration::from_millis(40));
    }
    false
}

struct Wire {
    reader: BufReader<std::net::TcpStream>,
    writer: std::net::TcpStream,
    transcript: Vec<String>,
}

impl Wire {
    fn connect(address: &str) -> Self {
        let start = Instant::now();
        let stream = loop {
            match std::net::TcpStream::connect(address) {
                Ok(stream) => break stream,
                Err(_) if start.elapsed() < Duration::from_secs(5) => {
                    thread::sleep(Duration::from_millis(40));
                }
                Err(error) => panic!("connect: {error}"),
            }
        };
        let writer = stream.try_clone().expect("clone");
        Self {
            reader: BufReader::new(stream),
            writer,
            transcript: Vec::new(),
        }
    }

    fn send(&mut self, message: &ClientMessage) {
        let line = encode_line(message).expect("encode");
        self.transcript.push(format!("C {}", sanitize(&line)));
        self.writer.write_all(line.as_bytes()).expect("write");
        self.writer.flush().expect("flush");
    }

    fn recv(&mut self) -> ServerMessage {
        let mut line = String::new();
        self.reader.read_line(&mut line).expect("read");
        self.transcript.push(format!("S {}", sanitize(&line)));
        decode_line(&line).expect("decode")
    }
}

fn sanitize(line: &str) -> String {
    // Never persist resume tokens in artifacts/transcripts.
    let mut out = line.trim_end().to_owned();
    if out.contains("\"token\"") || out.contains("resume_token") {
        out = out
            .split("\"token\"")
            .next()
            .unwrap_or(&out)
            .to_owned()
            + "\"token\":\"redacted\"}";
        if out.contains("resume_token") {
            out = "message{resume_token=redacted}".into();
        }
    }
    out
}

fn open_player(
    wire: &mut Wire,
    credential: SessionCredential,
) -> (u64, u64, u64, Option<String>, String) {
    wire.send(&ClientMessage::Hello {
        protocol_version: PROTOCOL_VERSION,
    });
    assert!(matches!(wire.recv(), ServerMessage::HelloAck { .. }));
    wire.send(&ClientMessage::SessionOpen {
        client_name: "demo".into(),
        role: SessionRole::Player,
        credential,
    });
    let ServerMessage::SessionOpened {
        observer_id,
        player_id,
        resume_token,
        ..
    } = wire.recv()
    else {
        panic!("expected SessionOpened");
    };
    let player_id = player_id.expect("player id");
    let ServerMessage::ProjectionSnapshot { revision, text, .. } = wire.recv() else {
        panic!("expected snapshot");
    };
    (observer_id, player_id, revision, resume_token, text)
}

#[test]
fn alpha_demo_journey_survives_host_restart() {
    let data_dir = std::env::temp_dir().join(format!(
        "nexus-demo-alpha-{}-{}",
        std::process::id(),
        Instant::now().elapsed().as_nanos()
    ));
    let _ = std::fs::remove_dir_all(&data_dir);

    let host = spawn_host(&data_dir);
    let mut wire = Wire::connect(&host.address);
    let (observer_id, player_id, revision, token, text) =
        open_player(&mut wire, SessionCredential::New);
    let token = token.expect("new session token");
    assert!(
        text.to_ascii_lowercase().contains("village")
            || text.contains("exits:")
            || text.contains("you:"),
        "initial Lens should show playable village context: {text}"
    );

    wire.send(&ClientMessage::ActionSubmit {
        action_id: 1,
        action: ClientAction::Move {
            to_boundary: "forest".into(),
            expected_revision: revision,
        },
    });
    let ServerMessage::ActionResult { outcome, .. } = wire.recv() else {
        panic!("expected ActionResult");
    };
    assert_eq!(outcome, ActionOutcome::Accepted);
    let _projection = wire.recv();

    // End Client session; keep credential values in locals only.
    drop(wire);
    drop(host);

    let host2 = spawn_host(&data_dir);
    let mut wire = Wire::connect(&host2.address);
    let (observer2, player2, _rev2, token2, text2) = open_player(
        &mut wire,
        SessionCredential::Resume {
            subject_id: player_id,
            observer_id: Some(observer_id),
            token: token.clone(),
        },
    );
    assert_eq!(observer2, observer_id);
    assert_eq!(player2, player_id);
    assert!(token2.is_none());
    assert!(!text2.is_empty());

    for line in &wire.transcript {
        assert!(
            !line.contains(token.as_str()),
            "resume token leaked into transcript: {line}"
        );
    }

    let _ = std::fs::remove_dir_all(&data_dir);
}

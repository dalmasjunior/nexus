//! Proves that a Client connects to a World host without in-process State access.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use nexus_protocol::{
    ActionOutcome, ClientMessage, PROTOCOL_VERSION, ServerMessage, decode_line, encode_line,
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
        .env("NEXUS_DATA_DIR", &data_dir)
        .env("RUST_LOG", "error")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn living-world host");

    wait_for_port(&address);
    Host { child, address }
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

#[test]
fn client_can_look_and_move_over_protocol() {
    let host = spawn_host();
    let stream = std::net::TcpStream::connect(&host.address).expect("connect");
    let mut writer = stream.try_clone().expect("clone");
    let mut reader = BufReader::new(stream);

    send(
        &mut writer,
        &ClientMessage::Hello {
            protocol_version: PROTOCOL_VERSION,
        },
    );
    let hello = recv(&mut reader);
    assert!(matches!(hello, ServerMessage::HelloAck { .. }));

    send(
        &mut writer,
        &ClientMessage::SessionOpen {
            client_name: "test-client".into(),
        },
    );
    assert!(matches!(
        recv(&mut reader),
        ServerMessage::SessionOpened { .. }
    ));

    let ServerMessage::ProjectionSnapshot {
        revision,
        text: first,
    } = recv(&mut reader)
    else {
        panic!("expected initial projection");
    };
    assert!(first.contains("village"));
    assert!(first.contains("traveler"));

    send(
        &mut writer,
        &ClientMessage::ActionMove {
            action_id: 1,
            to_boundary: "forest".into(),
            expected_revision: revision,
        },
    );

    let ServerMessage::ActionResult { outcome, .. } = recv(&mut reader) else {
        panic!("expected action result");
    };
    assert_eq!(outcome, ActionOutcome::Accepted);

    let ServerMessage::ProjectionSnapshot { text: second, .. } = recv(&mut reader) else {
        panic!("expected updated projection");
    };
    assert!(second.contains("@ forest"));
}

fn send(writer: &mut std::net::TcpStream, message: &ClientMessage) {
    let line = encode_line(message).expect("encode");
    writer.write_all(line.as_bytes()).expect("write");
    writer.flush().expect("flush");
}

fn recv(reader: &mut BufReader<std::net::TcpStream>) -> ServerMessage {
    let mut line = String::new();
    reader.read_line(&mut line).expect("read");
    decode_line(&line).expect("decode")
}

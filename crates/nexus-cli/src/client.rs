//! Network Client session for the Nexus wire protocol.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;

use nexus_protocol::{
    ActionOutcome, ClientMessage, PROTOCOL_VERSION, ServerMessage, decode_line, encode_line,
};

/// Connected Client session against an authoritative World host.
pub struct ClientSession {
    reader: BufReader<TcpStream>,
    writer: TcpStream,
    next_action_id: u64,
    last_revision: u64,
    last_projection: Option<String>,
}

impl ClientSession {
    /// Connects to a World host.
    pub fn connect(address: &str) -> std::io::Result<Self> {
        let stream = TcpStream::connect(address)?;
        let writer = stream.try_clone()?;
        Ok(Self {
            reader: BufReader::new(stream),
            writer,
            next_action_id: 1,
            last_revision: 0,
            last_projection: None,
        })
    }

    /// Performs Hello + SessionOpen and stores the initial projection.
    pub fn handshake(&mut self, client_name: &str) -> std::io::Result<()> {
        self.send(&ClientMessage::Hello {
            protocol_version: PROTOCOL_VERSION,
        })?;
        match self.recv()? {
            ServerMessage::HelloAck { .. } => {}
            ServerMessage::Error { message } => {
                return Err(std::io::Error::other(message));
            }
            other => {
                return Err(std::io::Error::other(format!(
                    "unexpected hello response: {other:?}"
                )));
            }
        }

        self.send(&ClientMessage::SessionOpen {
            client_name: client_name.into(),
        })?;
        match self.recv()? {
            ServerMessage::SessionOpened { .. } => {}
            ServerMessage::Error { message } => {
                return Err(std::io::Error::other(message));
            }
            other => {
                return Err(std::io::Error::other(format!(
                    "unexpected session response: {other:?}"
                )));
            }
        }

        self.await_projection()?;
        Ok(())
    }

    /// Returns the latest projection text.
    #[must_use]
    pub fn last_projection(&self) -> Option<&str> {
        self.last_projection.as_deref()
    }

    /// Requests a fresh projection snapshot.
    pub fn look(&mut self) -> std::io::Result<&str> {
        self.send(&ClientMessage::QueryLook)?;
        self.await_projection()?;
        Ok(self.last_projection.as_deref().unwrap_or(""))
    }

    /// Submits a movement intention by Boundary name.
    pub fn go(&mut self, destination: &str) -> std::io::Result<ActionOutcome> {
        let action_id = self.next_action_id;
        self.next_action_id += 1;
        self.send(&ClientMessage::ActionMove {
            action_id,
            to_boundary: destination.into(),
            expected_revision: self.last_revision,
        })?;

        let outcome = loop {
            match self.recv()? {
                ServerMessage::ActionResult {
                    action_id: response_id,
                    outcome,
                } if response_id == action_id => break outcome,
                ServerMessage::ProjectionSnapshot { revision, text } => {
                    self.last_revision = revision;
                    self.last_projection = Some(text);
                }
                ServerMessage::Error { message } => {
                    return Err(std::io::Error::other(message));
                }
                other => {
                    return Err(std::io::Error::other(format!(
                        "unexpected move response: {other:?}"
                    )));
                }
            }
        };

        if matches!(outcome, ActionOutcome::Accepted | ActionOutcome::Duplicate) {
            // Host sends an updated projection after accepted movement.
            let _ = self.await_projection();
        }
        Ok(outcome)
    }

    /// Lists are not fetched from the host yet; Clients only see projections.
    pub fn close(&mut self) -> std::io::Result<()> {
        self.send(&ClientMessage::SessionClose)
    }

    fn await_projection(&mut self) -> std::io::Result<()> {
        match self.recv()? {
            ServerMessage::ProjectionSnapshot { revision, text } => {
                self.last_revision = revision;
                self.last_projection = Some(text);
                Ok(())
            }
            ServerMessage::Error { message } => Err(std::io::Error::other(message)),
            other => Err(std::io::Error::other(format!(
                "expected projection snapshot, got {other:?}"
            ))),
        }
    }

    fn send(&mut self, message: &ClientMessage) -> std::io::Result<()> {
        let line = encode_line(message).map_err(std::io::Error::other)?;
        self.writer.write_all(line.as_bytes())?;
        self.writer.flush()
    }

    fn recv(&mut self) -> std::io::Result<ServerMessage> {
        let mut line = String::new();
        let read = self.reader.read_line(&mut line)?;
        if read == 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "world host closed the connection",
            ));
        }
        decode_line(&line).map_err(std::io::Error::other)
    }
}

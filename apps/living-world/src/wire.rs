//! Low-level wire helpers shared by transport and session layers.

use std::io::Write;
use std::net::TcpStream;

use nexus_protocol::{ServerMessage, encode_line};

pub(crate) fn send(writer: &mut TcpStream, message: &ServerMessage) -> std::io::Result<()> {
    let line = encode_line(message).map_err(std::io::Error::other)?;
    writer.write_all(line.as_bytes())?;
    writer.flush()
}

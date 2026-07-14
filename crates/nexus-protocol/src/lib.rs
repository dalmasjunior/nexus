//! Wire protocol between Nexus Clients and the authoritative runtime.
//!
//! Clients submit intentions and receive projections.
//! Clients never receive raw authoritative mutation APIs.

#![forbid(unsafe_code)]

mod codec;
mod messages;

pub use codec::{ProtocolError, decode_line, encode_line};
pub use messages::{ActionOutcome, ClientMessage, PROTOCOL_NAME, PROTOCOL_VERSION, ServerMessage};

/// Default local bind address for the first World server.
pub const DEFAULT_BIND: &str = "127.0.0.1:7420";

/// Crate identity.
pub const CRATE_NAME: &str = "nexus-protocol";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_client_hello() {
        let message = ClientMessage::Hello {
            protocol_version: PROTOCOL_VERSION,
        };
        let line = encode_line(&message).expect("encode");
        let decoded: ClientMessage = decode_line(&line).expect("decode");
        assert_eq!(decoded, message);
        assert_eq!(CRATE_NAME, "nexus-protocol");
    }
}

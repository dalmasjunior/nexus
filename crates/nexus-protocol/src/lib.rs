//! Wire protocol between Nexus Clients and the authoritative runtime.
//!
//! Clients submit intentions and receive Lens-filtered projections.
//! Clients never receive raw authoritative mutation APIs.

#![forbid(unsafe_code)]

mod codec;
mod messages;

pub use codec::{
    DEFAULT_MAX_FRAME_BYTES, ProtocolError, decode_line, encode_line, read_limited_line,
    read_limited_line_buf,
};
pub use messages::{
    ActionOutcome, ClientAction, ClientMessage, PROTOCOL_NAME, PROTOCOL_VERSION, QueryResultBody,
    ServerMessage, SessionCredential, SessionRole,
};

/// Default local bind address for the first World server.
pub const DEFAULT_BIND: &str = "127.0.0.1:7420";

/// Crate identity.
pub const CRATE_NAME: &str = "nexus-protocol";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_observer_protocol_messages() {
        let hello = ClientMessage::Hello {
            protocol_version: PROTOCOL_VERSION,
        };
        let line = encode_line(&hello).expect("encode");
        let decoded: ClientMessage = decode_line(&line).expect("deserialize");
        assert_eq!(decoded, hello);

        let submit = ClientMessage::ActionSubmit {
            action_id: 7,
            action: ClientAction::Move {
                to_boundary: "forest".into(),
                expected_revision: 3,
            },
        };
        let encoded = encode_line(&submit).expect("encode submit");
        assert!(encoded.contains("action_submit"));
        assert_eq!(CRATE_NAME, "nexus-protocol");
        assert_eq!(PROTOCOL_VERSION, 4);

        let open = ClientMessage::SessionOpen {
            client_name: "cli".into(),
            role: SessionRole::Player,
            credential: SessionCredential::Resume {
                subject_id: 1,
                observer_id: Some(2),
                token: "secret".into(),
            },
        };
        let open_line = encode_line(&open).expect("encode open");
        let open_decoded: ClientMessage = decode_line(&open_line).expect("decode open");
        assert_eq!(open_decoded, open);
        assert!(format!("{open:?}").contains("<redacted>"));
    }

    #[test]
    fn limited_line_rejects_oversized_frame() {
        use std::io::Cursor;
        let oversized = format!("{}\n", "x".repeat(DEFAULT_MAX_FRAME_BYTES + 1));
        let mut cursor = Cursor::new(oversized.into_bytes());
        let err = read_limited_line(&mut cursor, DEFAULT_MAX_FRAME_BYTES).unwrap_err();
        assert_eq!(err, ProtocolError::FrameTooLarge);
    }

    #[test]
    fn limited_line_accepts_frame_at_limit() {
        use std::io::Cursor;
        let exact = format!("{}\n", "y".repeat(DEFAULT_MAX_FRAME_BYTES));
        let mut cursor = Cursor::new(exact.into_bytes());
        let line = read_limited_line(&mut cursor, DEFAULT_MAX_FRAME_BYTES)
            .unwrap()
            .unwrap();
        assert_eq!(line.len(), DEFAULT_MAX_FRAME_BYTES);
    }
}

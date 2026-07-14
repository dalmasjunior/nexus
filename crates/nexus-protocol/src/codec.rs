//! Newline-delimited JSON codec.

use serde::{Serialize, de::DeserializeOwned};
use thiserror::Error;

/// Protocol codec errors.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ProtocolError {
    /// JSON serialization/deserialization failed.
    #[error("invalid protocol payload")]
    InvalidPayload,
}

/// Encodes a message as one JSON line including trailing newline.
pub fn encode_line<T: Serialize>(value: &T) -> Result<String, ProtocolError> {
    let mut line = serde_json::to_string(value).map_err(|_| ProtocolError::InvalidPayload)?;
    line.push('\n');
    Ok(line)
}

/// Decodes one JSON line into a message.
pub fn decode_line<T: DeserializeOwned>(line: &str) -> Result<T, ProtocolError> {
    serde_json::from_str(line.trim()).map_err(|_| ProtocolError::InvalidPayload)
}

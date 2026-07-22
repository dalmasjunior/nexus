//! Newline-delimited JSON codec with bounded frame reads.

use std::io::{BufRead, Read};

use serde::{Serialize, de::DeserializeOwned};
use thiserror::Error;

/// Default maximum JSON frame size in bytes (excluding newline).
pub const DEFAULT_MAX_FRAME_BYTES: usize = 65_536;

/// Protocol codec errors.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ProtocolError {
    /// JSON serialization/deserialization failed.
    #[error("invalid protocol payload")]
    InvalidPayload,
    /// Frame exceeded the configured size limit.
    #[error("frame exceeds maximum size")]
    FrameTooLarge,
    /// Input was not valid UTF-8.
    #[error("invalid utf-8 frame")]
    InvalidUtf8,
    /// Underlying I/O failed.
    #[error("io error")]
    Io,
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

/// Reads one newline-delimited frame with a hard size limit.
///
/// Returns `Ok(None)` on clean EOF before any bytes. Oversized frames yield
/// [`ProtocolError::FrameTooLarge`] without attempting JSON decode.
pub fn read_limited_line<R: Read>(
    reader: &mut R,
    max_bytes: usize,
) -> Result<Option<String>, ProtocolError> {
    let mut buf = Vec::new();
    let mut byte = [0_u8; 1];
    loop {
        match reader.read(&mut byte) {
            Ok(0) => {
                if buf.is_empty() {
                    return Ok(None);
                }
                break;
            }
            Ok(_) => {
                if byte[0] == b'\n' {
                    break;
                }
                if buf.len() >= max_bytes {
                    // Drain until newline or EOF so the next read starts cleanly,
                    // then report the overflow.
                    let mut drain = [0_u8; 1];
                    while reader.read(&mut drain).unwrap_or(0) == 1 && drain[0] != b'\n' {}
                    return Err(ProtocolError::FrameTooLarge);
                }
                buf.push(byte[0]);
            }
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => return Err(ProtocolError::Io),
        }
    }
    let line = String::from_utf8(buf).map_err(|_| ProtocolError::InvalidUtf8)?;
    Ok(Some(line))
}

/// Convenience wrapper over [`BufRead`] sources.
pub fn read_limited_line_buf<R: BufRead>(
    reader: &mut R,
    max_bytes: usize,
) -> Result<Option<String>, ProtocolError> {
    read_limited_line(reader, max_bytes)
}

//! Shared error conventions for Nexus crates.

use thiserror::Error;

/// Top-level error type for foundational runtime failures.
///
/// Domain-specific errors SHOULD be defined in their owning crates and converted
/// at boundaries when crossing into shared runtime surfaces.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum NexusError {
    /// An invariant required by the runtime was violated.
    #[error("invariant violated: {0}")]
    Invariant(&'static str),

    /// A requested identity or resource could not be found.
    #[error("not found: {0}")]
    NotFound(&'static str),

    /// A request was malformed or incomplete.
    #[error("invalid request: {0}")]
    InvalidRequest(&'static str),
}

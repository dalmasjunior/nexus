//! Shared error conventions for Nexus crates.

use thiserror::Error;

/// Top-level error type for foundational runtime failures.
///
/// Domain-specific rejection reasons remain distinguishable from transport or
/// programming errors through [`NexusError::Rejected`].
#[derive(Debug, Error, Clone, PartialEq, Eq)]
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

    /// Resolution rejected the Action without establishing a World fact.
    #[error("action rejected: {0}")]
    Rejected(&'static str),

    /// The Action conflicts with current Reality.
    #[error("conflict: {0}")]
    Conflict(&'static str),

    /// Durable persistence failed.
    #[error("persistence: {0}")]
    Persistence(String),
}

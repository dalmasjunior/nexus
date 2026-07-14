//! Shared result alias.

use crate::error::NexusError;

/// Convenience alias for foundational Nexus operations.
pub type NexusResult<T> = Result<T, NexusError>;

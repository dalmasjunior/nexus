//! World metadata, clock, Boundary, and connection records.

use nexus_core::{BoundaryId, WorldId, WorldTime};
use serde::{Deserialize, Serialize};

/// Stable World metadata.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldMetadata {
    /// World identity.
    pub id: WorldId,
    /// World name.
    pub name: String,
}

/// Logical World clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct WorldClock {
    /// Current World Time.
    pub time: WorldTime,
}

impl WorldClock {
    /// Advances the clock to the provided time when it moves forward.
    pub fn observe(&mut self, time: WorldTime) {
        if time > self.time {
            self.time = time;
        }
    }
}

/// Spatial Boundary inside a World.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoundaryRecord {
    /// Boundary identity.
    pub id: BoundaryId,
    /// Boundary name.
    pub name: String,
}

/// Undirected connection between two Boundaries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct BoundaryConnection {
    /// Lower Boundary identity.
    pub a: BoundaryId,
    /// Higher Boundary identity.
    pub b: BoundaryId,
}

impl BoundaryConnection {
    /// Creates a normalized undirected connection.
    #[must_use]
    pub fn new(left: BoundaryId, right: BoundaryId) -> Self {
        if left <= right {
            Self { a: left, b: right }
        } else {
            Self { a: right, b: left }
        }
    }

    /// Returns true when the connection links the two Boundaries.
    #[must_use]
    pub fn connects(self, left: BoundaryId, right: BoundaryId) -> bool {
        self == Self::new(left, right)
    }
}

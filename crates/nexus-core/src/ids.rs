//! Stable identity newtypes.

use std::fmt;

use serde::{Deserialize, Serialize};

macro_rules! id_newtype {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(u64);

        impl $name {
            /// Creates a new identity value.
            #[must_use]
            pub const fn new(value: u64) -> Self {
                Self(value)
            }

            /// Returns the raw identity value.
            #[must_use]
            pub const fn get(self) -> u64 {
                self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}({})", stringify!($name), self.0)
            }
        }
    };
}

id_newtype!(
    /// Identifies a World.
    WorldId
);
id_newtype!(
    /// Identifies an Entity inside a World.
    EntityId
);
id_newtype!(
    /// Identifies a spatial Boundary inside a World.
    BoundaryId
);
id_newtype!(
    /// Identifies an Action request.
    ActionId
);
id_newtype!(
    /// Identifies an Event.
    EventId
);
id_newtype!(
    /// Identifies an Event stream.
    StreamId
);
id_newtype!(
    /// Identifies a scheduled consequence awaiting reevaluation.
    ScheduleId
);
id_newtype!(
    /// Identifies a State Snapshot (never an Event).
    SnapshotId
);
id_newtype!(
    /// Identifies an Observer of World projections.
    ObserverId
);
id_newtype!(
    /// Identifies an external Player (agency), never an Entity.
    PlayerId
);
id_newtype!(
    /// Identifies an Account at the platform integration boundary.
    AccountId
);
id_newtype!(
    /// Identifies a Persona associated with a Player.
    PersonaId
);

/// Monotonic revision of authoritative World State.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize,
)]
#[serde(transparent)]
pub struct Revision(u64);

impl Revision {
    /// Creates a revision.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the raw revision value.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }

    /// Returns the next revision.
    #[must_use]
    pub const fn next(self) -> Self {
        Self(self.0 + 1)
    }
}

impl fmt::Display for Revision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Revision({})", self.0)
    }
}

/// Logical World Time used to order evolution inside a World.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize,
)]
#[serde(transparent)]
pub struct WorldTime(u64);

impl WorldTime {
    /// Creates a World Time value.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the raw World Time value.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }

    /// Advances World Time by one tick.
    #[must_use]
    pub const fn advance(self) -> Self {
        Self(self.0 + 1)
    }
}

impl fmt::Display for WorldTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "WorldTime({})", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_preserve_raw_values() {
        assert_eq!(WorldId::new(7).get(), 7);
        assert_eq!(EntityId::new(3).to_string(), "EntityId(3)");
        assert_eq!(Revision::new(1).next().get(), 2);
        assert_eq!(WorldTime::default().advance().get(), 1);
    }
}

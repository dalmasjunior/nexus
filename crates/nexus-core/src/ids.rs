//! Stable identity newtypes.
//!
//! These types exist so Milestone 1 can grow authoritative identity without
//! leaking raw integers across crate boundaries.

use std::fmt;

macro_rules! id_newtype {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_preserve_raw_values() {
        assert_eq!(WorldId::new(7).get(), 7);
        assert_eq!(EntityId::new(3).to_string(), "EntityId(3)");
    }
}

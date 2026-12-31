use std::error::Error;
use std::fmt::{self, Display, Formatter};

/// Reason a creature does not take a change.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CreatureError {
  /// The object is no creature.
  NotCreature { object: u64 },
  /// The creature is offline, where no system takes the request.
  Offline { object: u64 },
  /// Hits never stagger the creature.
  NeverStaggers { object: u64 },
}

impl Display for CreatureError {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    match self {
      Self::NotCreature { object } => write!(formatter, "object {object} is no creature"),
      Self::Offline { object } => write!(formatter, "creature {object} is offline"),
      Self::NeverStaggers { object } => {
        write!(
          formatter,
          "object {object} never staggers: its entity defines no stagger"
        )
      }
    }
  }
}

impl Error for CreatureError {}

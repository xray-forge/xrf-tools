use std::error::Error;
use std::fmt::{self, Display, Formatter};

/// Reason a creature does not take a change.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CreatureError {
  /// The object is no creature.
  NotCreature { object: u64 },
  /// What the creature is told to act on is no creature.
  TargetNotCreature { object: u64 },
  /// What the creature is told to act on is dead.
  TargetDead { object: u64 },
  /// The creature is told to act on itself.
  TargetsItself { object: u64 },
  /// The creature is offline, where no system takes the request.
  Offline { object: u64 },
  /// The creature is dead, and only the living take the change.
  Dead { object: u64 },
  /// The creature has no health settings, so every hit on it is dropped.
  TakesNoHits { object: u64 },
  /// Hits never stagger the creature.
  NeverStaggers { object: u64 },
}

impl Display for CreatureError {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    match self {
      Self::NotCreature { object } => write!(formatter, "object {object} is no creature"),
      Self::TargetNotCreature { object } => write!(formatter, "its target, object {object}, is no creature"),
      Self::TargetDead { object } => write!(formatter, "its target, creature {object}, is dead"),
      Self::TargetsItself { object } => write!(formatter, "creature {object} cannot be its own target"),
      Self::Offline { object } => write!(formatter, "creature {object} is offline"),
      Self::Dead { object } => write!(formatter, "creature {object} is dead"),
      Self::TakesNoHits { object } => write!(formatter, "creature {object} takes no hits"),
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

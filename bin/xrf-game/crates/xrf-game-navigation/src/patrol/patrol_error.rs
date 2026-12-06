use std::fmt;

/// Reason a patrol command is refused, naming the object by its raw id and the patrol by name.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PatrolError {
  /// No object has the id.
  ObjectNotFound {
    object: u64,
  },
  /// The object is the player.
  Player {
    object: u64,
  },
  /// The object is a squad of no members, so with no commander to walk.
  EmptySquad {
    object: u64,
  },
  /// The object is no stalker or monster.
  NotCreature {
    object: u64,
  },
  /// The object is offline, where A-Life moves it.
  Offline {
    object: u64,
  },
  Dead {
    object: u64,
  },
  /// Another object holds it.
  Held {
    object: u64,
    holder: u64,
  },
  /// The object's section gives no walking speed.
  NoSpeed {
    object: u64,
    section: String,
  },
  /// No spawn patrol has the name.
  PatrolNotFound {
    patrol: String,
  },
  /// The patrol has no points.
  PatrolEmpty {
    patrol: String,
  },
  /// The patrol lies on another level than the object.
  OtherLevel {
    object: u64,
    patrol: String,
  },
  /// A stop for an object following no patrol and holding no formation slot, or a squad none of whose members does.
  NotFollowing {
    object: u64,
  },
}

impl fmt::Display for PatrolError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::ObjectNotFound { object } => write!(formatter, "no object has id {object}"),
      Self::Player { object } => write!(formatter, "object {object} is the player, whom no patrol walks"),
      Self::EmptySquad { object } => write!(formatter, "object {object} is a squad with no members"),
      Self::NotCreature { object } => write!(formatter, "object {object} is no stalker or monster"),
      Self::Offline { object } => write!(formatter, "object {object} is offline, where only A-Life moves it"),
      Self::Dead { object } => write!(formatter, "object {object} is dead"),
      Self::Held { object, holder } => write!(formatter, "object {object} is held by object {holder}"),
      Self::NoSpeed { object, section } => write!(
        formatter,
        "object {object}'s section [{section}] gives no walking speed"
      ),
      Self::PatrolNotFound { patrol } => write!(formatter, "no patrol is named '{patrol}'"),
      Self::PatrolEmpty { patrol } => write!(formatter, "patrol '{patrol}' has no points"),
      Self::OtherLevel { object, patrol } => write!(formatter, "patrol '{patrol}' is not on object {object}'s level"),
      Self::NotFollowing { object } => write!(formatter, "object {object} follows no patrol"),
    }
  }
}

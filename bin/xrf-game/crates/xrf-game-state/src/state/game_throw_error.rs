use std::fmt;

use xrf_game_objects::EntityName;

/// Reason a throw is refused. A refused one changes nothing.
#[derive(Clone, Debug, PartialEq)]
pub enum GameThrowError {
  /// The entity is no projectile, or none has its name.
  NoProjectile { entity: EntityName },
  /// Speed below zero, too great or not a number.
  BadSpeed { speed: f32 },
  /// Nobody to throw it: no player with a body.
  NoPlayer,
  /// The registry has no id left.
  NoFreeId,
}

impl fmt::Display for GameThrowError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::NoProjectile { entity } => write!(formatter, "entity '{entity}' is no projectile to throw"),
      Self::BadSpeed { speed } => write!(formatter, "nothing is thrown at {speed} m/s"),
      Self::NoPlayer => write!(formatter, "there is no player to throw it"),
      Self::NoFreeId => write!(formatter, "the game has no id left for a new object"),
    }
  }
}

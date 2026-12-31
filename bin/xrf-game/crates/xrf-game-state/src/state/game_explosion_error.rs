use std::fmt;

use xrf_game_objects::EntityName;
use xrf_math::glam::Vec3;

/// Reason an explosion is refused. A refused one changes nothing.
#[derive(Clone, Debug, PartialEq)]
pub enum GameExplosionError {
  /// The entity does not explode, or none has its name.
  NoExplosion { entity: EntityName },
  /// Position outside the physics world's frame.
  OutsidePhysics { position: Vec3 },
}

impl fmt::Display for GameExplosionError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::NoExplosion { entity } => write!(formatter, "entity '{entity}' does not explode"),
      Self::OutsidePhysics { position } => write!(formatter, "{position} lies outside the physics world"),
    }
  }
}

use std::fmt;

use xrf_game_objects::EntityName;
use xrf_math::glam::Vec3;

/// Reason a blast is refused. A refused blast changes nothing.
#[derive(Clone, Debug, PartialEq)]
pub enum GameBlastError {
  /// The entity does not explode, or none has its name.
  NoBlast { entity: EntityName },
  /// Position outside the physics world's frame.
  OutsidePhysics { position: Vec3 },
}

impl fmt::Display for GameBlastError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::NoBlast { entity } => write!(formatter, "entity '{entity}' does not explode"),
      Self::OutsidePhysics { position } => write!(formatter, "{position} lies outside the physics world"),
    }
  }
}

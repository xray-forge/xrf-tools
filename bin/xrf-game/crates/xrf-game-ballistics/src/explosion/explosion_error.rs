use std::error::Error;
use std::fmt::{self, Display, Formatter};

use xrf_game_objects::EntityName;
use xrf_math::glam::Vec3;

/// Reason an explosion does not go off.
#[derive(Clone, Debug, PartialEq)]
pub enum ExplosionError {
  /// The entity does not explode.
  NoExplosion { entity: EntityName },
  /// The position is outside the frame of the physics world.
  OutsidePhysics { position: Vec3 },
}

impl Display for ExplosionError {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    match self {
      Self::NoExplosion { entity } => write!(formatter, "entity '{entity}' does not explode"),
      Self::OutsidePhysics { position } => write!(formatter, "{position} lies outside the physics world"),
    }
  }
}

impl Error for ExplosionError {}

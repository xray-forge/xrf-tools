use std::error::Error;
use std::fmt::{self, Display, Formatter};

use xrf_game_objects::EntityName;
use xrf_math::glam::Vec3;

/// Reason an object is not created in play.
#[derive(Clone, Debug, PartialEq)]
pub enum SpawnError {
  /// The game was opened without configs, so there is none to read a creature from.
  NoConfigs,
  /// The entity is neither a monster nor a stalker.
  NotCreature { entity: EntityName },
  /// The entity has no config section.
  NoSection { entity: EntityName },
  /// The section of the entity names no visual.
  NoVisual { entity: EntityName },
  /// The entity is no projectile.
  NotProjectile { entity: EntityName },
  /// The position is outside the frame of the physics world.
  OutsidePhysics { position: Vec3 },
  /// The game has no player, by whom the place is told.
  NoPlayer,
  /// The registry is out of ids.
  NoFreeId,
}

impl Display for SpawnError {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    match self {
      Self::NoConfigs => write!(formatter, "the game reads no configs to spawn from"),
      Self::NotCreature { entity } => write!(formatter, "'{entity}' is no monster or stalker"),
      Self::NoSection { entity } => write!(formatter, "'{entity}' has no section in system.ltx"),
      Self::NoVisual { entity } => write!(formatter, "'{entity}' names no visual"),
      Self::NotProjectile { entity } => write!(formatter, "entity '{entity}' is no projectile to throw"),
      Self::OutsidePhysics { position } => write!(formatter, "{position} lies outside the physics world"),
      Self::NoPlayer => write!(formatter, "the game holds no player, whose place it takes"),
      Self::NoFreeId => write!(formatter, "the game has no id left for a new object"),
    }
  }
}

impl Error for SpawnError {}

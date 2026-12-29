use std::fmt;

use xrf_game_objects::EntityName;

/// Reason a spawn is refused. A refused spawn creates nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameSpawnError {
  /// Game opened without a tree's configs.
  NoConfigs,
  /// Entity that is neither a monster nor a stalker.
  NotCreature { entity: EntityName },
  /// Entity without a config section in `system.ltx`.
  NoSection { entity: EntityName },
  /// Entity whose config section names no visual.
  NoVisual { entity: EntityName },
  /// Game without a record of its player to spawn ahead of.
  NoPlayer,
  /// Registry without a free id.
  NoFreeId,
}

impl fmt::Display for GameSpawnError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::NoConfigs => write!(formatter, "the game reads no configs to spawn from"),
      Self::NotCreature { entity } => write!(formatter, "'{entity}' is no monster or stalker"),
      Self::NoSection { entity } => write!(formatter, "'{entity}' has no section in system.ltx"),
      Self::NoVisual { entity } => write!(formatter, "'{entity}' names no visual"),
      Self::NoPlayer => write!(formatter, "the game holds no record of its player"),
      Self::NoFreeId => write!(formatter, "the registry has no free id"),
    }
  }
}

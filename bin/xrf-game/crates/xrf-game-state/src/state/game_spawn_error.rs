use std::fmt;

/// Reason a spawn is refused. A refused spawn creates nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameSpawnError {
  /// Game opened without a tree's configs.
  NoConfigs,
  /// Section without a class known to the game in `system.ltx`.
  NoClass { section: String },
  /// Class of neither a monster nor a stalker.
  NotCreature { section: String },
  /// Section without a visual.
  NoVisual { section: String },
  /// Game without a record of its player to spawn ahead of.
  NoPlayer,
  /// Registry without a free id.
  NoFreeId,
}

impl fmt::Display for GameSpawnError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::NoConfigs => write!(formatter, "the game reads no configs to spawn from"),
      Self::NoClass { section } => write!(formatter, "[{section}] has no class the game knows"),
      Self::NotCreature { section } => write!(formatter, "[{section}] is no monster or stalker"),
      Self::NoVisual { section } => write!(formatter, "[{section}] names no visual"),
      Self::NoPlayer => write!(formatter, "the game holds no record of its player"),
      Self::NoFreeId => write!(formatter, "the registry has no free id"),
    }
  }
}

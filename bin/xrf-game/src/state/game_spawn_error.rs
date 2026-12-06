use std::fmt;

/// Reason a spawn is refused, creating nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameSpawnError {
  /// The game was opened over no tree's configs.
  NoConfigs,
  /// `system.ltx` gives the section no class the game knows.
  NoClass { section: String },
  /// The section's class is neither a monster's nor a stalker's.
  NotCreature { section: String },
  /// The section names no visual.
  NoVisual { section: String },
  /// The game holds no record of its player to spawn ahead of.
  NoPlayer,
  /// The registry has no free id.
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

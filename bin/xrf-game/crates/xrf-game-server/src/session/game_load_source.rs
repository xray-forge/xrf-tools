use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use xrf_game_inventory::LoadoutChoice;
use xrf_game_save::SaveRead;
use xrf_game_state::GameRules;

/// Game a load opens: a new one or a save.
#[derive(Clone, Debug, PartialEq)]
pub enum GameLoadSource {
  /// New game with `rules`, whose random draws are keyed by `seed`. The same seed, rules and loadout start the same
  /// game.
  New {
    seed: u64,
    rules: GameRules,
    /// Items the player starts with; `None` for the loadout its creature definition names.
    loadout: Option<LoadoutChoice>,
  },
  /// Save `read` from the store and shown by `name`. It opens from its spawn, on the level that spawn starts on.
  Saved { name: String, read: Arc<SaveRead> },
}

impl GameLoadSource {
  /// Creates a new game with `rules` and the player's own loadout, keyed by `seed` or by a seed from the wall clock.
  pub fn new_game(seed: Option<u64>, rules: GameRules) -> Self {
    Self::New {
      seed: seed.unwrap_or_else(Self::create_seed),
      rules,
      loadout: None,
    }
  }

  /// Returns the loadout chosen for the player of a new game, if any.
  pub(crate) fn get_loadout(&self) -> Option<&LoadoutChoice> {
    match self {
      Self::New { loadout, .. } => loadout.as_ref(),
      Self::Saved { .. } => None,
    }
  }

  /// Returns the seed of the game's random draws: the new game's or the save's.
  pub(crate) fn get_seed(&self) -> u64 {
    match self {
      Self::New { seed, .. } => *seed,
      Self::Saved { name: _, read } => read.file.header.seed,
    }
  }

  /// Returns the rules the state is created with: the new game's, or the defaults for a save, whose body then sets its
  /// own.
  pub(crate) fn get_start_rules(&self) -> GameRules {
    match self {
      Self::New { rules, .. } => *rules,
      Self::Saved { .. } => GameRules::default(),
    }
  }

  /// Returns the save the game opens from; `None` for a new game.
  pub(crate) fn get_saved(&self) -> Option<&Arc<SaveRead>> {
    match self {
      Self::New { .. } => None,
      Self::Saved { name: _, read } => Some(read),
    }
  }

  /// Returns the seed that picks the loading picture: the new game's, or 0 for a save.
  pub(crate) fn get_picture_seed(&self) -> u64 {
    match self {
      Self::New { seed, .. } => *seed,
      Self::Saved { .. } => 0,
    }
  }

  /// Creates a seed from the wall clock's nanoseconds.
  pub fn create_seed() -> u64 {
    SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .map_or(0, |since| since.as_nanos() as u64)
  }
}

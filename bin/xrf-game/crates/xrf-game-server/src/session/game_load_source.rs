use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use xrf_game_save::SaveRead;
use xrf_game_state::GameRules;

/// Game a load opens on its level.
#[derive(Clone, Debug, PartialEq)]
pub enum GameLoadSource {
  /// New game played by `rules`, with every random draw keyed by `seed`, so the same seed and rules start the same
  /// game.
  New { seed: u64, rules: GameRules },
  /// The save shown by `name`, already `read` from its store, opened from the spawn it names and loaded on the level
  /// the spawn starts on.
  Saved { name: String, read: Arc<SaveRead> },
}

impl GameLoadSource {
  /// Creates a new game played by `rules`, keyed by `seed`, or by a seed made from the wall clock when none is given.
  pub fn new_game(seed: Option<u64>, rules: GameRules) -> Self {
    Self::New {
      seed: seed.unwrap_or_else(Self::create_seed),
      rules,
    }
  }

  /// Returns the seed every draw of the game is keyed by: the new game's, or the one the save's file holds.
  pub(crate) fn get_seed(&self) -> u64 {
    match self {
      Self::New { seed, rules: _ } => *seed,
      Self::Saved { name: _, read } => read.file.header.seed,
    }
  }

  /// Returns the rules the game's state is built with: the new game's, or the default ones for a save, whose body
  /// holds the rules it was played by and puts them in place as it loads.
  pub(crate) fn get_start_rules(&self) -> GameRules {
    match self {
      Self::New { seed: _, rules } => *rules,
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

  /// Returns the seed a loading picture is picked by: the new game's, 0 for a save, whose seed its file holds.
  pub(crate) fn get_picture_seed(&self) -> u64 {
    match self {
      Self::New { seed, rules: _ } => *seed,
      Self::Saved { .. } => 0,
    }
  }

  /// Creates a seed from wall clock nanoseconds, the only clock read for a new game.
  pub(crate) fn create_seed() -> u64 {
    SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .map_or(0, |since| since.as_nanos() as u64)
  }
}

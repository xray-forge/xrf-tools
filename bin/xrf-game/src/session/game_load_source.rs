use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use xrf_game_save::SaveRead;

/// Game a load opens on its level.
#[derive(Clone, Debug, PartialEq)]
pub enum GameLoadSource {
  /// New game with every random draw keyed by `seed`, so the same seed starts the same game.
  New { seed: u64 },
  /// The save shown by `name`, already `read` from its store, opened from the spawn it names and loaded on the level
  /// the spawn starts on.
  Saved { name: String, read: Arc<SaveRead> },
}

impl GameLoadSource {
  /// Creates a new game keyed by `seed`, or by a seed made from the wall clock when none is given.
  pub fn new_game(seed: Option<u64>) -> Self {
    Self::New {
      seed: seed.unwrap_or_else(Self::create_seed),
    }
  }

  /// Returns the seed every draw of the game is keyed by: the new game's, or the one the save's file holds.
  pub fn get_seed(&self) -> u64 {
    match self {
      Self::New { seed } => *seed,
      Self::Saved { name: _, read } => read.file.header.seed,
    }
  }

  /// Returns the save the game opens from; `None` for a new game.
  pub fn get_saved(&self) -> Option<&Arc<SaveRead>> {
    match self {
      Self::New { .. } => None,
      Self::Saved { name: _, read } => Some(read),
    }
  }

  /// Returns the seed a loading picture is picked by: the new game's, 0 for a save, whose seed its file holds.
  pub fn get_picture_seed(&self) -> u64 {
    match self {
      Self::New { seed } => *seed,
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

use std::time::{SystemTime, UNIX_EPOCH};

/// Game a load opens on its level.
// todo: a saved game, once saves are written and read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameLoadSource {
  /// New game with every random draw keyed by `seed`, so the same seed starts the same game.
  New { seed: u64 },
}

impl GameLoadSource {
  /// Creates a new game keyed by `seed`, or by a seed made from the wall clock when none is given.
  pub fn new_game(seed: Option<u64>) -> Self {
    Self::New {
      seed: seed.unwrap_or_else(Self::create_seed),
    }
  }

  /// Creates a seed from wall clock nanoseconds, the only clock read for a new game.
  fn create_seed() -> u64 {
    SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .map_or(0, |since| since.as_nanos() as u64)
  }
}

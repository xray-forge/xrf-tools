use std::fmt::{self, Display, Formatter};

use xrf_game_objects::{StateDigest, StateHasher};

use crate::state::game_state::GameState;

/// Hash of the game state between two ticks, so a replay is compared with its recording one number at a time. It covers
/// the seed, time, every object registry table, A-Life state, the level graph place and player movement; physics is
/// covered through the player it moves.
///
/// Each part of the state implements [`StateDigest`] by naming every field, so a new field does not build until it is
/// digested or skipped with a reason. A [`StateHasher`] hashes the values eight bytes at a time, stable across builds, without
/// formatting or allocating. A change to the hashed data parts older recordings at their first digest; a test pins the
/// digest of a fixed state.
// todo: hash the state's saved bytes instead, once the game's state is written to a save.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GameStateDigest(u64);

impl GameStateDigest {
  /// Ticks between two digests of a recorded or replayed session: one simulated second.
  pub const INTERVAL: u64 = 100;

  /// Computes the digest of `state` at `tick`.
  pub fn of(tick: u64, state: &GameState) -> Self {
    xrf_profiler::scope!("state digest");

    let mut hasher: StateHasher = StateHasher::default();

    tick.digest(&mut hasher);
    state.digest(&mut hasher);

    Self(hasher.get_hash())
  }
}

impl Display for GameStateDigest {
  /// Formats the digest as sixteen hexadecimal digits, as recordings write it.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    write!(formatter, "{:016x}", self.0)
  }
}

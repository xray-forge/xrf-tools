use std::fmt::{self, Display, Formatter};

use xrf_game_archive::{Archived, DigestWriter, StateHasher};

use crate::state::game_saved::GameSaved;
use crate::state::game_state::GameState;

/// Hash of the game state between two ticks, so a replay is compared with its recording one number at a time. It covers
/// the seed, time, every object registry table, A-Life state, the level graph place and player movement; physics is
/// covered through the player it moves.
///
/// It digests what [`GameState::write_saved`] writes, each part archived from its declaration and the rest named with
/// why a save leaves it out, so a new field does not build until it is placed. A [`StateHasher`] hashes the values eight bytes at a time, stable across builds, without
/// formatting or allocating. A change to the hashed data parts older recordings at their first digest; a test pins the
/// digest of a fixed state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GameStateDigest(u64);

impl GameStateDigest {
  /// Ticks between two digests of a recorded or replayed session: one simulated second.
  pub const INTERVAL: u64 = 100;

  /// Computes the digest of `state` at `tick`.
  pub fn of(tick: u64, state: &GameState) -> Self {
    xrf_profiler::scope!("state digest");

    let mut hasher: StateHasher = StateHasher::default();

    hasher.write_value(&tick);
    state.write_saved(&mut DigestWriter::new(&mut hasher));

    Self(hasher.get_hash())
  }

  /// Computes the digest at `tick` of the parts a save copied, the digest of the state they were copied from, as a save
  /// off the loop's thread records it.
  pub fn of_saved(tick: u64, saved: &GameSaved) -> Self {
    let mut hasher: StateHasher = StateHasher::default();

    hasher.write_value(&tick);
    saved.write(&mut DigestWriter::new(&mut hasher));

    Self(hasher.get_hash())
  }

  /// Creates the digest of hash `value`, as a walk taking the digest's values beside others hashed them.
  pub(crate) fn new(value: u64) -> Self {
    Self(value)
  }

  /// The digest as a number, as a save's header keeps it.
  pub fn get_value(self) -> u64 {
    self.0
  }
}

impl Display for GameStateDigest {
  /// Formats the digest as sixteen hexadecimal digits, as recordings write it.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    write!(formatter, "{:016x}", self.0)
  }
}

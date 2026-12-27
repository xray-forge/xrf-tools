use std::fmt::{self, Display, Formatter};

use xrf_game_serialization::{DigestWriter, StateHasher, StateSerialize};

use crate::state::game_saved::GameSaved;
use crate::state::game_state::GameState;

/// Hash of the game state between two ticks, which a replay compares with its recording.
///
/// It covers what [`GameState::write_saved`] writes: the seed, time, every object registry table, A-Life state, the
/// level graph place and player movement. Physics is covered only through the player it moves. A [`StateHasher`] hashes
/// the values eight bytes at a time, stable across builds, without formatting or allocating.
///
/// After a change to the hashed data, older recordings differ at their first digest; a test pins the digest of a fixed
/// state.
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

  /// Computes the digest at `tick` of the parts a save copied, equal to that of the state they came from. A save
  /// written off the loop's thread records it.
  pub fn of_saved(tick: u64, saved: &GameSaved) -> Self {
    let mut hasher: StateHasher = StateHasher::default();

    hasher.write_value(&tick);
    saved.write(&mut DigestWriter::new(&mut hasher));

    Self(hasher.get_hash())
  }

  /// Creates a digest from the hash `value`, computed by a walk that hashed the state for other digests too.
  pub(crate) fn new(value: u64) -> Self {
    Self(value)
  }

  /// Returns the digest as a number, as a save's header keeps it.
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

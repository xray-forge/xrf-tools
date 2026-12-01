use std::fmt::{self, Display, Formatter};

use xrf_game_objects::{StateDigest, StateHasher};

use crate::state::game_state::GameState;

/// A number standing for the game's state between two ticks: two sessions whose states agree have the same one, and
/// two that parted almost surely do not, so a replay is compared with its recording a number at a time. It covers what
/// the steps move: the game's seed and time, every table of the object registry (the player's record among them),
/// what A-Life keeps between updates, the level's place on the game graph and the player's movement. The physics world
/// is covered through what it moves, the player, as no engine compares one whole.
///
/// The tick and the state are fed to a [`StateHasher`] (FNV-1a over their values' bytes, the same on every build)
/// through [`StateDigest`], which every part of the state implements by naming each of its fields, so a field added
/// does not build until it is digested or left out with why. It walks the whole state once, formatting and allocating
/// nothing, and is taken at an interval, never every tick. A change to what reaches the hasher moves every digest, so
/// `GameRecordingHeader::VERSION` goes up with it; a test pins the digest of a fixed state to it.
// todo: hash the state's saved bytes instead, once the game's state is written to a save.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GameStateDigest(u64);

impl GameStateDigest {
  /// Ticks between two digests of a recorded or replayed session: one a simulated second.
  pub const INTERVAL: u64 = 100;

  /// The digest of `state` as it stands at `tick`.
  pub fn of(tick: u64, state: &GameState) -> Self {
    xrf_profiler::scope!("state digest");

    let mut hasher: StateHasher = StateHasher::default();

    tick.digest(&mut hasher);
    state.digest(&mut hasher);

    Self(hasher.get_hash())
  }
}

impl Display for GameStateDigest {
  /// Sixteen hexadecimal digits, as a recording writes it.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    write!(formatter, "{:016x}", self.0)
  }
}

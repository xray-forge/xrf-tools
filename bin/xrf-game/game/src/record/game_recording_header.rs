use serde::{Deserialize, Serialize};
use xrf_error::{XrfError, XrfResult};
use xrf_game_loop::LoopClock;
use xrf_game_movement::MovementMode;

use crate::session::game_load_request::GameLoadRequest;
use crate::session::game_load_source::GameLoadSource;

/// First recording line: what the session started from, which a replay starts from again. The game tree is not named; a
/// replay on a different tree diverges at its first digest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameRecordingHeader {
  /// Recording format version; other versions are refused.
  pub version: u32,
  /// Spawn name in the tree, the level being its actor's.
  pub spawn: String,
  /// New game seed.
  pub seed: u64,
  /// Player movement mode at the session start.
  pub mode: MovementMode,
  /// Loop ticks per second.
  pub tick_rate: u32,
}

impl GameRecordingHeader {
  /// Format version this build writes and replays. A recording is a debugging aid, not a save: before the first
  /// release the format stays at 1 and makes no compatibility promise, so a recording may not replay on later builds.
  pub const VERSION: u32 = 1;

  /// Creates the header of the session `request` opens, at the default loop rate.
  pub fn of(request: &GameLoadRequest) -> Self {
    let GameLoadSource::New { seed } = request.game;

    Self {
      version: Self::VERSION,
      spawn: request.spawn.clone(),
      seed,
      mode: request.mode,
      tick_rate: LoopClock::DEFAULT_TICK_RATE,
    }
  }

  /// Checks that this build can replay the recording.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a different format version or tick rate.
  pub fn check(&self) -> XrfResult<()> {
    if self.version != Self::VERSION {
      return Err(XrfError::new_invalid_error(format!(
        "the recording is of format {}, and this build replays format {}",
        self.version,
        Self::VERSION
      )));
    }

    if self.tick_rate != LoopClock::DEFAULT_TICK_RATE {
      return Err(XrfError::new_invalid_error(format!(
        "the recording stepped {} ticks a second, and this build steps {}",
        self.tick_rate,
        LoopClock::DEFAULT_TICK_RATE
      )));
    }

    Ok(())
  }
}

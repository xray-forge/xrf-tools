use serde::{Deserialize, Serialize};
use uuid::Uuid;
use xrf_error::{XrfError, XrfResult};
use xrf_game_loop::LoopClock;
use xrf_game_movement::MovementMode;

use crate::session::game_load_request::GameLoadRequest;

/// First recording line: what the session started from, which a replay starts from again, and the spawn it was read
/// from, so a replay on another tree is refused before it starts rather than parting at its first digest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameRecordingHeader {
  /// Recording format version; other versions are refused.
  pub version: u32,
  /// Spawn name in the tree, the level being its actor's.
  pub spawn: String,
  /// The spawn's own GUID, as its header carries it: the tree's identity, as X-Ray matches a save to its spawn.
  pub spawn_guid: Uuid,
  /// New game seed.
  pub seed: u64,
  /// Player movement mode at the session start.
  pub mode: MovementMode,
  /// Loop ticks per second.
  pub tick_rate: u32,
  /// The state's fields by path ([`crate::GameStateDigests`]), whose values each digest line holds in this order; none
  /// in a recording made before fields were named, whose parting names no field.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub fields: Vec<String>,
}

impl GameRecordingHeader {
  /// Format version this build writes and replays. A recording is a debugging aid, not a save: before the first
  /// release the format stays at 1 and makes no compatibility promise, so a recording may not replay on later builds.
  pub const VERSION: u32 = 1;

  /// Creates the header of the session `request` opens as a new game of `seed` from the spawn of `spawn_guid`, at the
  /// default loop rate, naming no fields until its recorder names the state's (`with_fields`).
  pub fn of(request: &GameLoadRequest, seed: u64, spawn_guid: Uuid) -> Self {
    Self {
      version: Self::VERSION,
      spawn: request.spawn.clone(),
      spawn_guid,
      seed,
      mode: request.mode,
      tick_rate: LoopClock::DEFAULT_TICK_RATE,
      fields: Vec::new(),
    }
  }

  /// Returns the header naming the state's `fields`, as its recording writes it.
  pub fn with_fields(self, fields: Vec<String>) -> Self {
    Self { fields, ..self }
  }

  /// Checks that this build can replay the recording.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a different format version or tick rate.
  pub fn check(&self) -> XrfResult<()> {
    if self.version != Self::VERSION {
      return Err(XrfError::invalid(format!(
        "the recording is of format {}, and this build replays format {}",
        self.version,
        Self::VERSION
      )));
    }

    if self.tick_rate != LoopClock::DEFAULT_TICK_RATE {
      return Err(XrfError::invalid(format!(
        "the recording stepped {} ticks a second, and this build steps {}",
        self.tick_rate,
        LoopClock::DEFAULT_TICK_RATE
      )));
    }

    Ok(())
  }

  /// Checks that the recording was made from the spawn of `spawn_guid`, the one the tree replaying it holds.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a recording of another spawn, which its states would part from at the first digest.
  pub fn check_spawn(&self, spawn_guid: Uuid) -> XrfResult<()> {
    if self.spawn_guid != spawn_guid {
      return Err(XrfError::invalid(format!(
        "the recording was made from spawn '{}' of GUID {}, and this tree's is {spawn_guid}",
        self.spawn, self.spawn_guid
      )));
    }

    Ok(())
  }
}

use std::path::Path;

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use xrf_error::{XrfError, XrfResult};
use xrf_game_loop::LoopClock;
use xrf_game_movement::MovementMode;
use xrf_game_state::GameRules;

use crate::session::game_load_request::GameLoadRequest;

/// First recording line: what the session started from, which a replay starts from again, and the spawn it was read
/// from, so a replay on another tree is refused before it starts rather than parting at its first digest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameRecordingHeader {
  /// Recording format version; other versions are refused.
  pub(crate) version: u32,
  /// Spawn name in the tree, the level being its actor's.
  pub spawn: String,
  /// The spawn's own GUID, as its header carries it: the tree's identity, as X-Ray matches a save to its spawn.
  pub(crate) spawn_guid: Uuid,
  /// New game seed.
  pub seed: u64,
  /// The rules the session opened with: the new game's, or those of the save it started from. Required, so a header
  /// naming none is refused at its line.
  pub rules: GameRules,
  /// Player movement mode at the session start.
  pub mode: MovementMode,
  /// Loop ticks per second.
  pub(crate) tick_rate: u32,
  /// The state's fields by path ([`xrf_game_state::GameStateDigests`]), whose values each digest line holds in this
  /// order; none in a recording made before fields were named, whose parting names no field.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub(crate) fields: Vec<String>,
}

impl GameRecordingHeader {
  /// Format version this build writes and replays. A recording is a debugging aid, not a save: before the first
  /// release the format stays at 1 and makes no compatibility promise, so a recording may not replay on later builds.
  pub(crate) const VERSION: u32 = 1;

  /// Creates the header of the session `request` opens as a new game of `seed` from the spawn of `spawn_guid`, at the
  /// default loop rate, naming no fields and the rules the state is built with until its recorder names the opened
  /// state's (`with_opened`): a save's rules are read only as it loads.
  pub(crate) fn of(request: &GameLoadRequest, seed: u64, spawn_guid: Uuid) -> Self {
    Self {
      version: Self::VERSION,
      spawn: request.spawn.clone(),
      spawn_guid,
      seed,
      rules: request.game.get_start_rules(),
      mode: request.mode,
      tick_rate: LoopClock::DEFAULT_TICK_RATE,
      fields: Vec::new(),
    }
  }

  /// Returns the header naming the opened state's `fields` and the `rules` it plays by, as its recording writes it.
  pub(crate) fn with_opened(self, fields: Vec<String>, rules: GameRules) -> Self {
    Self { rules, fields, ..self }
  }

  /// Checks that this build can replay the recording.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a different format version or tick rate.
  pub(crate) fn check(&self) -> XrfResult<()> {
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

  /// Checks that the header of the recording `file` names the `rules` its replay's game opened with: the new game's, or
  /// those of the save the recording starts from, which its load put in place.
  ///
  /// # Errors
  ///
  /// Returns an invalid error naming both for other rules, a header saying the game played by rules it did not.
  pub(crate) fn check_rules(&self, file: &Path, rules: GameRules) -> XrfResult<()> {
    if self.rules != rules {
      return Err(XrfError::invalid(format!(
        "line 1 of the recording '{}' names the rules {}, and the game it opens plays by {}",
        file.display(),
        Self::format_rules(self.rules),
        Self::format_rules(rules)
      )));
    }

    Ok(())
  }

  /// Returns `rules` as a header line writes them.
  fn format_rules(rules: GameRules) -> String {
    serde_json::to_string(&rules).unwrap_or_else(|_| format!("{rules:?}"))
  }

  /// Checks that the recording was made from the spawn of `spawn_guid`, the one the tree replaying it holds.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a recording of another spawn, which its states would part from at the first digest.
  pub(crate) fn check_spawn(&self, spawn_guid: Uuid) -> XrfResult<()> {
    if self.spawn_guid != spawn_guid {
      return Err(XrfError::invalid(format!(
        "the recording was made from spawn '{}' of GUID {}, and this tree's is {spawn_guid}",
        self.spawn, self.spawn_guid
      )));
    }

    Ok(())
  }
}

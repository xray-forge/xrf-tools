use std::path::Path;

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use xrf_error::{XrfError, XrfResult};
use xrf_game_inventory::LoadoutChoice;
use xrf_game_loop::LoopClock;
use xrf_game_movement::MovementMode;
use xrf_game_state::GameRules;

use crate::session::game_load_request::GameLoadRequest;

/// First line of a recording: the start of the session, and the spawn it was read from, so a replay on another tree is
/// refused before it starts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameRecordingHeader {
  /// Version of the recording format; other versions are refused.
  pub(crate) version: u32,
  /// Name of the spawn in the tree. The level is the one its actor is placed on.
  pub spawn: String,
  /// GUID from the spawn's header, which identifies the spawn, as X-Ray matches a save to its spawn.
  pub(crate) spawn_guid: Uuid,
  /// Seed of the new game.
  pub seed: u64,
  /// Rules the session opened with: the new game's, or those of its save. A header without rules is refused.
  pub rules: GameRules,
  /// Loadout chosen for the player of the new game; without one, the player has that of its creature definition.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub loadout: Option<LoadoutChoice>,
  /// Movement mode of the player at the start.
  pub mode: MovementMode,
  /// Loop ticks per second.
  pub(crate) tick_rate: u32,
  /// Fields of the state by path ([`xrf_game_state::GameStateDigests`]), in the order each digest line holds their
  /// values; empty in a recording that names no fields.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub(crate) fields: Vec<String>,
}

impl GameRecordingHeader {
  /// Version this build writes and replays. A recording is a debugging aid, not a save: before the first release the
  /// format stays at 1, so a recording may not replay on later builds.
  pub(crate) const VERSION: u32 = 1;

  /// Creates the header of the session `request` opens with `seed` from the spawn `spawn_guid`, at the default tick
  /// rate. It names no fields yet, and a save's rules are known only after it loads, so `with_opened` sets both.
  pub(crate) fn of(request: &GameLoadRequest, seed: u64, spawn_guid: Uuid) -> Self {
    Self {
      version: Self::VERSION,
      spawn: request.spawn.clone(),
      spawn_guid,
      seed,
      rules: request.game.get_start_rules(),
      loadout: request.game.get_loadout().cloned(),
      mode: request.mode,
      tick_rate: LoopClock::DEFAULT_TICK_RATE,
      fields: Vec::new(),
    }
  }

  /// Returns the header with the opened state's `fields` and `rules`.
  pub(crate) fn with_opened(self, fields: Vec<String>, rules: GameRules) -> Self {
    Self { rules, fields, ..self }
  }

  /// Checks that this build can replay the recording.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for another format version or tick rate.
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

  /// Checks that the header of the recording `file` names the `rules` its replay opened with.
  ///
  /// # Errors
  ///
  /// Returns an invalid error naming both when the rules differ.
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

  /// Formats `rules` as in a header line.
  fn format_rules(rules: GameRules) -> String {
    serde_json::to_string(&rules).unwrap_or_else(|_| format!("{rules:?}"))
  }

  /// Checks that the recording was made from the spawn `spawn_guid`.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a recording of another spawn.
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

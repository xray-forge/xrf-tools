use std::path::Path;

use serde::{Deserialize, Serialize};
use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};
use xrf_game_graph::WorldGraph;
use xrf_game_inventory::LoadoutChoice;
use xrf_game_loop::LoopClock;
use xrf_game_movement::MovementMode;
use xrf_game_objects::EntityName;
use xrf_game_state::{GameRules, NewGame};

use crate::session::game_load_source::GameLoadSource;
use crate::session::game_session_request::GameSessionRequest;

/// First line of a recording: the start of the session and the world it is played in, so a replay on another tree is
/// refused before it starts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameRecordingHeader {
  /// Version of the recording format; other versions are refused.
  pub(crate) version: u32,
  /// Fingerprint of the world graph, in hexadecimal.
  pub(crate) world: String,
  /// Seed of the new game.
  pub(crate) seed: u64,
  /// Rules the session opened with: the new game's, or those of its save. A header without rules is refused.
  pub(crate) rules: GameRules,
  /// Entity the player plays; without one, the actor placed.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub(crate) actor: Option<EntityName>,
  /// Loadout chosen for the player of the new game; without one, the player has that of its entity.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub(crate) loadout: Option<LoadoutChoice>,
  /// Facts the new game starts with, by name, where they differ from their defaults.
  #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
  pub(crate) facts: BTreeMap<String, String>,
  /// Level of the save the session opened from; without one, the level the player is placed on.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub(crate) level: Option<String>,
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

  /// Creates the header of the session `request` opens in the world of `graph`, at the default tick rate. It names
  /// no fields yet, and a save's rules are known only after it loads, so `with_opened` sets both.
  pub(crate) fn of(request: &GameSessionRequest, graph: &WorldGraph) -> Self {
    let game: NewGame = request.game.clone();

    Self {
      version: Self::VERSION,
      world: Self::format_world(graph),
      seed: game.seed,
      rules: game.rules,
      actor: game.actor,
      loadout: game.loadout,
      facts: game.facts,
      level: request.level.clone(),
      mode: request.mode,
      tick_rate: LoopClock::DEFAULT_TICK_RATE,
      fields: Vec::new(),
    }
  }

  /// Returns the game the session started as, whole, and its level, so that its replay starts the same one.
  pub fn into_source(self) -> GameLoadSource {
    GameLoadSource::Recorded {
      game: NewGame {
        seed: self.seed,
        rules: self.rules,
        actor: self.actor,
        loadout: self.loadout,
        facts: self.facts,
      },
      level: self.level,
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
  pub(crate) fn check_rules(&self, file: &Path, rules: &GameRules) -> XrfResult<()> {
    if self.rules != *rules {
      return Err(XrfError::invalid(format!(
        "line 1 of the recording '{}' names the rules {}, and the game it opens plays by {}",
        file.display(),
        Self::format_rules(&self.rules),
        Self::format_rules(rules)
      )));
    }

    Ok(())
  }

  /// Formats `rules` as in a header line.
  fn format_rules(rules: &GameRules) -> String {
    serde_json::to_string(rules).unwrap_or_else(|_| format!("{rules:?}"))
  }

  /// Checks that the recording was made in the world of `graph`: on the same levels, joined the same way.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for another world.
  pub(crate) fn check_world(&self, graph: &WorldGraph) -> XrfResult<()> {
    let world: String = Self::format_world(graph);

    if self.world != world {
      return Err(XrfError::invalid(format!(
        "the recording was made in the world {}, and the levels of this tree make the world {world}",
        self.world
      )));
    }

    Ok(())
  }

  /// Formats the fingerprint of `graph` as in a header line.
  fn format_world(graph: &WorldGraph) -> String {
    format!("{:016x}", graph.get_fingerprint())
  }
}

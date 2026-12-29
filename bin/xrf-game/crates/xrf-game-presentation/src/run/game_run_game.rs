use std::path::PathBuf;

use xrf_game_server::{GameRecordingRequest, GameSimulation};
use xrf_game_state::GameRules;

/// Running game of a run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameRunGame {
  pub(crate) level: String,
  pub(crate) seed: u64,
  /// Rules it is played by; `None` until the loop published them.
  pub(crate) rules: Option<GameRules>,
  /// Tick of the latest frame; `None` before the first.
  pub(crate) tick: Option<u64>,
  /// File the game is recorded to; `None` when not recording.
  pub(crate) record: Option<PathBuf>,
  /// File the game replays; `None` when not replaying.
  pub(crate) replay: Option<PathBuf>,
}

impl From<&GameSimulation> for GameRunGame {
  fn from(simulation: &GameSimulation) -> Self {
    let (record, replay): (Option<PathBuf>, Option<PathBuf>) = match simulation.get_recording() {
      Some(GameRecordingRequest::Record(file)) => (Some(file.clone()), None),
      Some(GameRecordingRequest::Replay { file, record, .. }) => (record.clone(), Some(file.clone())),
      None => (None, None),
    };

    Self {
      level: simulation.get_level().to_owned(),
      seed: simulation.get_seed(),
      rules: simulation.get_rules(),
      tick: simulation.get_latest().map(|latest| latest.tick),
      record,
      replay,
    }
  }
}

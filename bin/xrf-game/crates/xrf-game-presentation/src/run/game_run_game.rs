use std::path::PathBuf;

use xrf_game_contract::Difficulty;
use xrf_game_server::{GameRecordingRequest, GameSimulation};

/// Running game of a run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameRunGame {
  pub(crate) level: String,
  /// Spawn the game started from.
  pub(crate) spawn: String,
  pub(crate) seed: u64,
  /// Difficulty; `None` until the loop published the rules.
  pub(crate) difficulty: Option<Difficulty>,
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
      spawn: simulation.get_spawn().to_owned(),
      seed: simulation.get_seed(),
      difficulty: simulation.get_rules().map(|rules| rules.difficulty),
      tick: simulation.get_latest().map(|latest| latest.tick),
      record,
      replay,
    }
  }
}

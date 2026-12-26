use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use xrf_game_loop::{LoopFrame, LoopPace, LoopRead};
use xrf_game_presentation::{GameRunning, GameStreamedLevel, GameView};
use xrf_game_server::{GameRecordingRequest, GameSimulation};
use xrf_game_state::GameFrame;

/// Running game as presentation holds it, copied from main thread state and the loop snapshots without a loop read.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GamePresentationStatusGame {
  /// Level shown, as the load named it.
  pub(crate) level: String,
  /// Levels the view holds: the one shown, then any kept loaded beside it.
  pub(crate) levels: Vec<GameStreamedLevel>,
  /// Seed the game was created with.
  pub(crate) seed: u64,
  /// Simulation state the loop last published: running, paused with its reasons, or stepping to a tick.
  pub(crate) sim_state: LoopPace,
  /// Weather cycle last requested; `None` when the game has no cycle.
  pub(crate) weather_cycle: Option<String>,
  /// Latest loop frame; `None` before the first. Its tick, day and elapsed time may lag a direct loop read by one tick.
  pub(crate) latest: Option<Arc<LoopFrame<GameFrame>>>,
  /// Frame published before `latest`, one tick apart; `latest` itself while only one was published, `None` before the
  /// first.
  pub(crate) previous: Option<Arc<LoopFrame<GameFrame>>>,
  /// File the session records to, which for a replay ends with the replay; `None` when not recording.
  pub(crate) record_path: Option<PathBuf>,
  /// File the session replays; `None` when not replaying.
  pub(crate) replay_path: Option<PathBuf>,
  /// Whether a replay is still playing, which drops live commands.
  pub(crate) is_replaying: bool,
}

impl GamePresentationStatusGame {
  /// Reads the state of `running`, its `simulation` and the levels `view` holds at `now`.
  pub(crate) fn read(running: &GameRunning, simulation: &GameSimulation, view: &GameView, now: Instant) -> Self {
    let recording: Option<&GameRecordingRequest> = simulation.get_recording();
    // Both frames are read under one lock, so a tick published in between cannot separate them.
    let frames: Option<LoopRead<GameFrame>> = simulation.get_loop().get_snapshots().read(now);

    Self {
      level: simulation.get_level().to_owned(),
      levels: running.list_levels(view, simulation.get_level()),
      seed: simulation.get_seed(),
      sim_state: simulation.get_pace(),
      weather_cycle: running.get_weather().get_cycle().map(str::to_owned),
      latest: frames.as_ref().map(|frames| Arc::clone(&frames.latest)),
      previous: frames.map(|frames| frames.previous),
      record_path: recording.and_then(|recording| match recording {
        GameRecordingRequest::Record(file) => Some(file.clone()),
        GameRecordingRequest::Replay { record, .. } => record.clone(),
      }),
      replay_path: recording.and_then(|recording| match recording {
        GameRecordingRequest::Replay { file, .. } => Some(file.clone()),
        GameRecordingRequest::Record(_) => None,
      }),
      is_replaying: simulation.get_loop().is_replaying(),
    }
  }

  /// Returns the game milliseconds since the start at the latest frame, or `None` before the first.
  pub(crate) fn get_elapsed_ms(&self) -> Option<u64> {
    self.latest.as_deref().map(|latest| latest.state.elapsed)
  }
}

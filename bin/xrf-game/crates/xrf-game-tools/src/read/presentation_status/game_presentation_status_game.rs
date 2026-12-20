use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use xrf_game_loop::{LoopFrame, LoopPace, LoopRead};
use xrf_game_presentation::{GameRunning, GameStreamedLevel, GameView};
use xrf_game_server::{GameRecordingRequest, GameSimulation};
use xrf_game_state::GameFrame;

/// Running game state as presentation holds it, copied from main thread state and the loop snapshots without asking the
/// loop: level, the levels the view holds, seed, simulation state, weather cycle, latest frames, and recording or
/// replay.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GamePresentationStatusGame {
  /// Level shown, as the load named it.
  pub(crate) level: String,
  /// Levels the view holds: the one shown, then any kept loaded beside it.
  pub(crate) levels: Vec<GameStreamedLevel>,
  /// Seed the game was created with.
  pub(crate) seed: u64,
  /// Simulation state last published by the loop snapshots: running, paused with its reasons, or stepping to a tick.
  pub(crate) sim_state: LoopPace,
  /// Weather cycle last asked to play; `None` where the game has no cycle.
  pub(crate) weather_cycle: Option<String>,
  /// Latest loop frame; `None` before the first. Its tick, day and elapsed time
  /// may lag a direct loop read by one tick.
  pub(crate) latest: Option<Arc<LoopFrame<GameFrame>>>,
  /// Frame published before `latest`, read with it so the two are a tick apart; `latest` itself while only one was
  /// published, `None` before the first.
  pub(crate) previous: Option<Arc<LoopFrame<GameFrame>>>,
  /// File the session records to, a replay's up to its end; `None` when not recording.
  pub(crate) record_path: Option<PathBuf>,
  /// File the session replays; `None` when not replaying.
  pub(crate) replay_path: Option<PathBuf>,
  /// Whether the replay still plays, dropping live commands; false once it ends or without a replay.
  pub(crate) is_replaying: bool,
}

impl GamePresentationStatusGame {
  /// Reads the state of `running`, its `simulation` and the levels `view` holds at `now`.
  pub(crate) fn read(running: &GameRunning, simulation: &GameSimulation, view: &GameView, now: Instant) -> Self {
    let recording: Option<&GameRecordingRequest> = simulation.get_recording();
    // Both frames under the snapshots' one lock, so a tick published between two reads cannot part them.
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

  /// Returns game milliseconds since the start as of the latest frame; `None` before the first frame.
  pub(crate) fn get_elapsed_ms(&self) -> Option<u64> {
    self.latest.as_deref().map(|latest| latest.state.elapsed)
  }
}

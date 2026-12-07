use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use xrf_game_loop::{LoopFrame, LoopPace, LoopRead};

use crate::run::game_running::GameRunning;
use crate::session::game_recording_request::GameRecordingRequest;
use crate::state::game_frame::GameFrame;

/// Running game state as presentation holds it, copied from main thread state and the loop snapshots without asking the
/// loop: level, seed, simulation state, weather cycle, latest frames, and recording or replay.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GamePresentationStatusGame {
  /// Level shown, as the load named it.
  pub level: String,
  /// Seed the game was created with.
  pub seed: u64,
  /// Simulation state last published by the loop snapshots: running, paused with its reasons, or stepping to a tick.
  pub sim_state: LoopPace,
  /// Weather cycle last asked to play; `None` where the level offers none the game has.
  pub weather_cycle: Option<String>,
  /// Latest loop frame; `None` before the first. Its tick, day and elapsed time may lag a direct loop read by one tick.
  pub latest: Option<Arc<LoopFrame<GameFrame>>>,
  /// Frame published before `latest`, read with it so the two are a tick apart; `latest` itself while only one was
  /// published, `None` before the first.
  pub previous: Option<Arc<LoopFrame<GameFrame>>>,
  /// File the session records to, a replay's up to its end; `None` when not recording.
  pub record_path: Option<PathBuf>,
  /// File the session replays; `None` when not replaying.
  pub replay_path: Option<PathBuf>,
  /// Whether the replay still plays, dropping live commands; false once it ends or without a replay.
  pub is_replaying: bool,
}

impl GamePresentationStatusGame {
  /// Reads the state of `running` at `now`.
  pub(crate) fn read(running: &GameRunning, now: Instant) -> Self {
    let recording: Option<&GameRecordingRequest> = running.get_recording();
    // Both frames under the snapshots' one lock, so a tick published between two reads cannot part them.
    let frames: Option<LoopRead<GameFrame>> = running.get_loop().get_snapshots().read(now);

    Self {
      level: running.get_level().to_owned(),
      seed: running.get_seed(),
      sim_state: running.get_pace(),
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
      is_replaying: running.get_loop().is_replaying(),
    }
  }

  /// Returns game milliseconds since the start as of the latest frame; `None` before the first frame.
  pub(crate) fn get_elapsed_ms(&self) -> Option<u64> {
    self.latest.as_deref().map(|latest| latest.state.elapsed)
  }
}

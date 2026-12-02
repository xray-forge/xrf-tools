use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use xrf_game_loop::{LoopFrame, LoopPace, LoopRead};

use crate::run::game_running::GameRunning;
use crate::session::game_recording_request::GameRecordingRequest;
use crate::state::game_frame::GameFrame;

/// Where the running game stands as presentation holds it, copied from what the main thread keeps and the loop's feed
/// publishes, never asked of the loop: the level shown, the seed, how the loop moves, the weather cycle asked, the
/// latest frame, and the recording written or the replay followed.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GamePresentationStatusGame {
  /// The level shown, as the load named it.
  pub level: String,
  /// The seed the game was made with.
  pub seed: u64,
  /// How the loop moves, as its feed last published it: running, paused with the reasons that pause it, or stepping to
  /// the tick it holds still at.
  pub sim_state: LoopPace,
  /// The weather cycle presentation last asked to play, none where the level offers none the game has.
  pub weather_cycle: Option<String>,
  /// The loop's latest frame, none before its first: its tick, day and elapsed game time are the latest frame's, which
  /// may stand a tick behind a read of the loop itself.
  pub latest: Option<Arc<LoopFrame<GameFrame>>>,
  /// The frame the loop published before the latest, read with it, so the two are a tick apart; the latest itself
  /// while only one was published, none before the first.
  pub previous: Option<Arc<LoopFrame<GameFrame>>>,
  /// The file the session was started to record to, none unless one was.
  pub record_path: Option<PathBuf>,
  /// The file of the session replayed, none unless one was.
  pub replay_path: Option<PathBuf>,
  /// Whether the replay still plays, letting live commands go; false once it ended, and for a session replaying none.
  pub is_replaying: bool,
}

impl GamePresentationStatusGame {
  /// Where `running` stands at `now`.
  pub(crate) fn read(running: &GameRunning, now: Instant) -> Self {
    let recording: Option<&GameRecordingRequest> = running.get_recording();
    // Both frames under the feed's one lock, so a tick published between two reads cannot part them.
    let frames: Option<LoopRead<GameFrame>> = running.get_loop().get_feed().read(now);

    Self {
      level: running.get_level().to_owned(),
      seed: running.get_seed(),
      sim_state: running.get_pace(),
      weather_cycle: running.get_weather().get_cycle().map(str::to_owned),
      latest: frames.as_ref().map(|frames| Arc::clone(&frames.latest)),
      previous: frames.map(|frames| frames.previous),
      record_path: recording.and_then(|recording| match recording {
        GameRecordingRequest::Record(file) => Some(file.clone()),
        GameRecordingRequest::Replay(_) => None,
      }),
      replay_path: recording.and_then(|recording| match recording {
        GameRecordingRequest::Replay(file) => Some(file.clone()),
        GameRecordingRequest::Record(_) => None,
      }),
      is_replaying: running.get_loop().is_replaying(),
    }
  }

  /// The latest frame's game milliseconds since the game began, none before the loop's first frame.
  pub(crate) fn get_elapsed_ms(&self) -> Option<u64> {
    self.latest.as_deref().map(|latest| latest.state.elapsed)
  }
}

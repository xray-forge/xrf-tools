use std::path::PathBuf;

use xrf_game_movement::MovementMode;

use crate::session::game_load_source::GameLoadSource;
use crate::session::game_recording_request::GameRecordingRequest;

/// Request to load a game. The level is the one its spawn's actor is placed on.
#[derive(Clone, Debug, PartialEq)]
pub struct GameLoadRequest {
  /// Root directory of the tree: an installation, unpacked `gamedata` or packed archives.
  pub tree: PathBuf,
  pub game: GameLoadSource,
  pub mode: MovementMode,
  /// Recording to write or replay; `None` for an unrecorded session.
  pub recording: Option<GameRecordingRequest>,
  /// Whether the loop starts under the developer pause. A new game still runs its first tick, so its objects are
  /// placed.
  pub is_paused: bool,
}

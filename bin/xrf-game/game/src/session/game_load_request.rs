use std::path::PathBuf;

use xrf_game_movement::MovementMode;

use crate::session::game_load_source::GameLoadSource;
use crate::session::game_recording_request::GameRecordingRequest;

/// Load request: game tree, level, game source and player movement mode. Any asker, such as the command line, builds
/// one; the load reads nothing else.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameLoadRequest {
  /// Tree root folder: an installation, unpacked `gamedata` or packed archives, as the tools mount it.
  pub tree: PathBuf,
  /// Level name in the tree.
  pub level: String,
  pub game: GameLoadSource,
  pub mode: MovementMode,
  /// Recording to write or replay; `None` for an unrecorded session.
  pub recording: Option<GameRecordingRequest>,
  /// Whether the loop starts under the developer pause, holding its first tick until resumed or stepped.
  pub is_paused: bool,
}

use std::path::PathBuf;

use xrf_game_movement::MovementMode;

use crate::session::game_load_source::GameLoadSource;
use crate::session::game_recording_request::GameRecordingRequest;

/// Load request: game tree, spawn, game source and player movement mode. Any asker, such as the command line or the
/// console's `start`, builds one; the load reads nothing else. The level is the one the spawn's actor stands on.
#[derive(Clone, Debug, PartialEq)]
pub struct GameLoadRequest {
  /// Tree root directory: an installation, unpacked `gamedata` or packed archives, as the tools mount it.
  pub tree: PathBuf,
  /// Spawn name in the tree's `spawns` directory (`all` reads `spawns\all.spawn`).
  pub spawn: String,
  pub game: GameLoadSource,
  pub mode: MovementMode,
  /// Recording to write or replay; `None` for an unrecorded session.
  pub recording: Option<GameRecordingRequest>,
  /// Whether the loop starts under the developer pause, holding until resumed or stepped; a level A-Life has not yet
  /// updated is stepped once first, so its objects stand.
  pub is_paused: bool,
}

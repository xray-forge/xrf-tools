use std::time::Instant;

use xrf_game_state::GameInventoryModel;

use crate::layer::game_player_taken::GamePlayerTaken;
use crate::view::game_camera_manager::GameCameraManager;

/// Play state player input reads: view target, loop held or replaying, what the latest frame took, the inventory
/// held, mouse sensitivity and the instant.
pub struct GamePlayerSituation<'a> {
  /// View target and the actor's control rotation.
  pub camera_manager: &'a GameCameraManager,
  /// Whether the loop is paused or stepping; false without a game.
  pub is_held: bool,
  /// Whether the loop replays, dropping player commands; false without a game.
  pub is_replaying: bool,
  /// What the latest frame took; `None` without a game or before the first frame.
  pub taken: Option<GamePlayerTaken>,
  /// The player's latest inventory model; `None` without a game or before the first.
  pub inventory: Option<&'a GameInventoryModel>,
  /// Radians per mouse count, from input settings.
  pub sensitivity: f32,
  /// Input instant.
  pub now: Instant,
}

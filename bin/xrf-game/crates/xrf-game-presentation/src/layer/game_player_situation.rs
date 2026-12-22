use std::time::Instant;

use xrf_game_loop::LoopPace;
use xrf_game_server::GameFlowStage;

use crate::layer::game_player_taken::GamePlayerTaken;
use crate::view::game_camera_manager::GameCameraManager;

/// Play state player input reads: view target, player held or loop replaying, what the latest frame took, mouse
/// sensitivity and the instant.
pub struct GamePlayerSituation<'a> {
  /// View target and the actor's control rotation.
  pub camera_manager: &'a GameCameraManager,
  /// Whether the player is held ([`Self::is_player_held`]).
  pub is_held: bool,
  /// Whether the loop replays, dropping player commands; false without a game.
  pub is_replaying: bool,
  /// What the latest frame took; `None` without a game or before the first frame.
  pub taken: Option<GamePlayerTaken>,
  /// Radians per mouse count, from input settings.
  pub sensitivity: f32,
  /// Input instant.
  pub now: Instant,
}

impl GamePlayerSituation<'_> {
  /// Returns whether the player is held at flow `stage` with the loop at `pace`, `None` without a game: while the loop
  /// is paused or stepping, and under a load, whose view covers the level though the loop may run on beneath it.
  pub(crate) fn is_player_held(stage: GameFlowStage, pace: Option<&LoopPace>) -> bool {
    stage == GameFlowStage::Loading || pace.is_some_and(|pace| !pace.is_running())
  }
}

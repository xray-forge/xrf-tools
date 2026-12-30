use std::time::Instant;

use xrf_game_loop::LoopPace;
use xrf_game_server::GameFlowStage;

use crate::layer::game_player_taken::GamePlayerTaken;
use crate::view::game_camera_manager::GameCameraManager;

/// State of play that player input depends on.
pub struct GamePlayerSituation<'a> {
  /// View target and the actor's control rotation.
  pub camera_manager: &'a GameCameraManager,
  /// Whether the player is held (`Self::is_player_held`).
  pub is_held: bool,
  /// Whether the loop replays, which drops player commands; false without a game.
  pub is_replaying: bool,
  /// Input state of the latest frame; `None` without a game or before the first frame.
  pub taken: Option<GamePlayerTaken>,
  /// Mouse sensitivity in radians per count, without a sight.
  pub sensitivity: f32,
  /// Time of the input.
  pub now: Instant,
}

impl GamePlayerSituation<'_> {
  /// Returns whether the player is held at flow `stage` with the loop at `pace`, which is `None` without a game.
  ///
  /// The player is held while the loop is paused or stepping, and during a load, under which the loop may still run.
  pub(crate) fn is_player_held(stage: GameFlowStage, pace: Option<&LoopPace>) -> bool {
    stage == GameFlowStage::Loading || pace.is_some_and(|pace| !pace.is_running())
  }
}

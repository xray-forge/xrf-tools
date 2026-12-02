use std::time::Instant;

use crate::layer::game_player_taken::GamePlayerTaken;
use crate::view::game_viewpoint::GameViewpoint;

/// Play state player input reads: view target, loop held or replaying, what the latest frame took, mouse sensitivity
/// and the instant.
pub(crate) struct GamePlayerSituation<'a> {
  /// View target and the actor's look.
  pub viewpoint: &'a GameViewpoint,
  /// Whether the loop is paused or stepping; false without a game.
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

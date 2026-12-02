use xrf_game_loop::LoopPauseReason;

/// Game pause reasons for its loop. Each asker releases only its own, so closing a menu never resumes a game the
/// developer paused.
pub(crate) struct GamePauseReason;

impl GamePauseReason {
  /// Developer pause: console `pause` and `step`, Escape where the game has it, the Pause key, the bar Time menu, the
  /// weather panel controls and `--paused`.
  pub(crate) const DEVELOPER: LoopPauseReason = LoopPauseReason::new("developer");
}

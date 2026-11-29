use xrf_game_loop::LoopPauseReason;

/// The game's names for the holds it puts on its loop. Each asker lets go only its own, so a menu closing never
/// resumes a game the developer paused.
pub(crate) struct GamePauseReason;

impl GamePauseReason {
  /// The developer's pause: the console's `pause` and `step`, Escape where the game has it, the Pause key, the bar's
  /// Time menu, the weather panel's controls and `--paused`.
  pub(crate) const DEVELOPER: LoopPauseReason = LoopPauseReason::new("developer");
}

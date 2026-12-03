use xrf_game_loop::LoopPauseReason;

/// Game pause reasons for its loop. Each asker releases only its own, so closing a menu never resumes a game the
/// developer paused.
pub(crate) struct GamePauseReason;

impl GamePauseReason {
  /// Developer pause: console `pause` and `step`, the Pause key, the bar Time menu, the weather panel controls and
  /// `--paused`.
  pub(crate) const DEVELOPER: LoopPauseReason = LoopPauseReason::new("developer");

  /// Menu open over a game: console `menu`, Escape where the game has it, and the menu's Resume.
  pub(crate) const MENU: LoopPauseReason = LoopPauseReason::new("menu");

  /// Level change loading: held from `jump_to_level`, or a replay entering a level, until the level streamed in.
  pub(crate) const LOAD: LoopPauseReason = LoopPauseReason::new("load");
}

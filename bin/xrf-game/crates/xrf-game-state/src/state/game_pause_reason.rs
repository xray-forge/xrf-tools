use xrf_game_loop::LoopPauseReason;

/// Pause reasons of the game's loop. Each requester releases only its own reason, so closing a menu never resumes a
/// game the developer paused.
pub struct GamePauseReason;

impl GamePauseReason {
  /// Developer pause: console `pause` and `step`, the Pause key, the bar's Time menu, the weather panel and `--paused`.
  pub const DEVELOPER: LoopPauseReason = LoopPauseReason::new("developer");

  /// Menu open over a game: console `menu`, Escape in play, and the menu's Resume.
  pub const MENU: LoopPauseReason = LoopPauseReason::new("menu");

  /// Level loading: held from `jump_to_level`, or a replay entering a level, until the level has streamed in.
  pub const LOAD: LoopPauseReason = LoopPauseReason::new("load");
}

use xrf_game_loop::{LoopPace, LoopPauseReason};

/// Pause reasons of the game's loop. Each requester releases only its own reason, so closing a menu never resumes a
/// game the developer paused.
pub struct GamePauseReason;

impl GamePauseReason {
  /// Developer pause: console `pause` and `step`, the Pause key, the bar's Time menu, the weather panel and `--paused`.
  pub const DEVELOPER: LoopPauseReason = LoopPauseReason::new("developer");

  /// Menu open over a game: console `menu`, Escape in play, and the menu's Resume.
  pub const MENU: LoopPauseReason = LoopPauseReason::new("menu");

  /// Loading view over the game: held from a game's opening, a level change or a save put in place until the view
  /// has drawn the level.
  pub const LOAD: LoopPauseReason = LoopPauseReason::new("load");

  /// Returns whether someone holds the loop at `pace`, still or stepping. A loop that only a load holds does not count,
  /// as it runs on by itself once the load ends.
  pub fn is_held_by_request(pace: &LoopPace) -> bool {
    pace.get_holds().iter().any(|reason| *reason != Self::LOAD)
  }
}

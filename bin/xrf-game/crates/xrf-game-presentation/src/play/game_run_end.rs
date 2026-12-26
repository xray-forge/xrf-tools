use xrf_game_server::GameReplayVerdict;

use crate::play::game_quit_reason::GameQuitReason;

/// Normal end of a run's play.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameRunEnd {
  /// Quit by the player or an agent.
  Quit(GameQuitReason),
  /// End of a replay started with `--exit-at-end`, with its verdict.
  Replayed(GameReplayVerdict),
}

impl GameRunEnd {
  /// Describes the end for the exit line.
  pub fn describe(&self) -> String {
    match self {
      Self::Quit(reason) => reason.describe(),
      Self::Replayed(_) => String::from("the replay reached its recording's end"),
    }
  }
}

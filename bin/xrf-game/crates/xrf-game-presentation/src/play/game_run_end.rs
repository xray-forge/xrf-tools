use xrf_game_server::GameReplayVerdict;

use crate::play::game_quit_reason::GameQuitReason;

/// How a run's play ended short of one that cannot go on: a quit by the player or an agent, or the end of a replay
/// asked to end the run there (`--exit-at-end`), with its verdict.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameRunEnd {
  /// The player or an agent quit, for the reason given.
  Quit(GameQuitReason),
  /// The replay reached its recording's end, with how it met the recording.
  Replayed(GameReplayVerdict),
}

impl GameRunEnd {
  /// Says why the run ended, for the exit line.
  pub fn describe(&self) -> String {
    match self {
      Self::Quit(reason) => reason.describe(),
      Self::Replayed(_) => String::from("the replay reached its recording's end"),
    }
  }
}

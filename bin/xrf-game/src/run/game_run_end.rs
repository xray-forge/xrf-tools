use crate::record::game_replay_verdict::GameReplayVerdict;
use crate::run::game_quit_reason::GameQuitReason;

/// How a game run ended without failing: a quit by the player or an agent, or the end of a replay asked to end the run
/// there (`--exit-at-end`), with its verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameRunEnd {
  /// The player or an agent quit, for the reason given.
  Quit(GameQuitReason),
  /// The replay reached its recording's end, with how it met the recording.
  Replayed(GameReplayVerdict),
}

impl GameRunEnd {
  /// Returns the process exit code: 0 for a quit, else the replay verdict's (`GameReplayVerdict::get_exit_code`).
  pub fn get_exit_code(&self) -> u8 {
    match self {
      Self::Quit(_) => 0,
      Self::Replayed(verdict) => verdict.get_exit_code(),
    }
  }

  /// Says why the run ended, for the exit line.
  pub fn describe(&self) -> String {
    match self {
      Self::Quit(reason) => reason.describe(),
      Self::Replayed(_) => String::from("the replay reached its recording's end"),
    }
  }
}

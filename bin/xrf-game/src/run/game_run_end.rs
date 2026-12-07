use crate::record::game_replay_verdict::GameReplayVerdict;

/// How a game run ended without failing: a quit by the player or an agent, or the end of a replay asked to end the run
/// there (`--exit-at-end`), with its verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameRunEnd {
  /// The player or an agent quit.
  Quit,
  /// The replay reached its recording's end, with how it met the recording.
  Replayed(GameReplayVerdict),
}

impl GameRunEnd {
  /// Returns the process exit code: 0 for a quit, else the replay verdict's (`GameReplayVerdict::get_exit_code`).
  pub fn get_exit_code(&self) -> u8 {
    match self {
      Self::Quit => 0,
      Self::Replayed(verdict) => verdict.get_exit_code(),
    }
  }
}

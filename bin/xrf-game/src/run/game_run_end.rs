use xrf_game_state::{GameReplayOutcome, GameReplayVerdict};
use xrf_game_wire::GameLaunch;

use crate::run::game_quit_reason::GameQuitReason;

/// How a game run ended without failing: a quit by the player or an agent, or the end of a replay asked to end the run
/// there (`--exit-at-end`), with its verdict.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameRunEnd {
  /// The player or an agent quit, for the reason given.
  Quit(GameQuitReason),
  /// The replay reached its recording's end, with how it met the recording.
  Replayed(GameReplayVerdict),
}

impl GameRunEnd {
  /// Returns the process exit code: 0 for a quit or a replay that passed, else the one the bridge reads as a parting
  /// ([`GameLaunch::PARTED_EXIT_CODE`]).
  pub fn get_exit_code(&self) -> u8 {
    match self {
      Self::Quit(_) => 0,
      Self::Replayed(verdict) => match verdict.get_outcome() {
        GameReplayOutcome::Passed => 0,
        GameReplayOutcome::Parted => GameLaunch::PARTED_EXIT_CODE,
      },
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

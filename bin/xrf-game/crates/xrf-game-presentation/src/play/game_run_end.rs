use xrf_game_server::GameReplayVerdict;

use crate::play::game_quit_reason::GameQuitReason;

/// How a game run ended short of one that cannot run: a quit by the player or an agent, the end of a replay asked to
/// end the run there (`--exit-at-end`), with its verdict, a line of the `console` verb that failed, or the configs
/// checked by `validate-configs`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameRunEnd {
  /// The player or an agent quit, for the reason given.
  Quit(GameQuitReason),
  /// The replay reached its recording's end, with how it met the recording.
  Replayed(GameReplayVerdict),
  /// A line of the `console` verb failed, the line given, ending the run with the lines after it unrun.
  LineFailed(String),
  /// The `validate-configs` verb checked the tree's configs.
  ConfigsValidated {
    /// Whether no check failed, warnings aside.
    is_valid: bool,
  },
}

impl GameRunEnd {
  /// Says why the run ended, for the exit line.
  pub fn describe(&self) -> String {
    match self {
      Self::Quit(reason) => reason.describe(),
      Self::Replayed(_) => String::from("the replay reached its recording's end"),
      Self::LineFailed(line) => format!("the console line '{line}' failed"),
      Self::ConfigsValidated { is_valid: true } => String::from("the configs are valid"),
      Self::ConfigsValidated { is_valid: false } => String::from("the configs failed a check"),
    }
  }
}

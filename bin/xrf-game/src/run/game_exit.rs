use xrf_game_presentation::GameRunEnd;
use xrf_game_server::GameReplayOutcome;
use xrf_game_wire::GameLaunch;

/// How a run that could run ended: the process's exit code, and why it ended, which the exit line logs. Each run says
/// its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameExit {
  /// The process's exit code.
  pub(crate) code: u8,
  /// Why the run ended.
  pub(crate) reason: String,
}

impl GameExit {
  /// Exit code of a run that did what it was asked.
  pub(crate) const SUCCESS_CODE: u8 = 0;

  /// Exit code of a run whose console line failed, the one a run that cannot run exits with too.
  pub(crate) const FAILURE_CODE: u8 = 1;

  /// Exit code of `validate-configs` when a check failed, `xrf-cli`'s for a failed check, so a script tells configs to
  /// fix from a run that could not check them.
  pub(crate) const INVALID_CONFIGS_CODE: u8 = 3;

  /// Creates the exit with `code`, for `reason`.
  pub(crate) fn new(code: u8, reason: impl Into<String>) -> Self {
    Self {
      code,
      reason: reason.into(),
    }
  }
}

impl From<GameRunEnd> for GameExit {
  /// The exit of play that ended so: a success for a quit or a replay that passed, and the code the bridge reads as a
  /// parting ([`GameLaunch::PARTED_EXIT_CODE`]) for one that parted.
  fn from(end: GameRunEnd) -> Self {
    let code: u8 = match &end {
      GameRunEnd::Quit(_) => Self::SUCCESS_CODE,
      GameRunEnd::Replayed(verdict) => match verdict.get_outcome() {
        GameReplayOutcome::Passed => Self::SUCCESS_CODE,
        GameReplayOutcome::Parted => GameLaunch::PARTED_EXIT_CODE,
      },
    };

    Self::new(code, end.describe())
  }
}

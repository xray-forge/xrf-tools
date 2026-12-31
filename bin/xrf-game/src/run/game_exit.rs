use xrf_game_presentation::GameRunEnd;
use xrf_game_server::GameReplayOutcome;
use xrf_game_wire::GameLaunch;

/// End of a run: its exit code and the reason, which the exit line logs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameExit {
  /// Exit code of the process.
  pub(crate) code: u8,
  /// Reason the run ended.
  pub(crate) reason: String,
}

impl GameExit {
  /// Exit code of a run that succeeded.
  pub(crate) const SUCCESS_CODE: u8 = 0;

  /// Exit code of a failed console line, and of a run that cannot run.
  pub(crate) const FAILURE_CODE: u8 = 1;

  /// Exit code of `run-scenarios` when a scenario failed. It differs from the code of a run that could play none.
  pub(crate) const FAILED_SCENARIO_CODE: u8 = 2;

  /// Exit code of `validate-configs` when a check failed, the same as `xrf-cli`'s, and of `import-xray-definitions`
  /// when the game would refuse the written files. It differs from the code of a run that could not check them.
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
  /// Returns success for a quit or a replay that passed, and [`GameLaunch::PARTED_EXIT_CODE`] for a replay that parted
  /// from its recording.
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

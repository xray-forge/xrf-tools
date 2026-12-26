use std::ffi::OsString;

use clap::error::ErrorKind;
use clap::{CommandFactory, Parser};

use crate::arguments::game_arguments::GameArguments;
use crate::launch::game_launch_answer::GameLaunchAnswer;
use crate::launch::game_launch_run::GameLaunchRun;

/// Launch plan read once from the command line by [`Self::parse`].
///
/// `GameLaunchPlan::read` refuses contradicting options before the run starts. A save or a recording's header is read
/// from disk only once the run starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameLaunchPlan {
  /// Request the build answers by itself.
  Answer(GameLaunchAnswer),
  /// Run on a game tree.
  Run(GameLaunchRun),
}

impl GameLaunchPlan {
  /// Reads the process's command line into its plan.
  ///
  /// # Errors
  ///
  /// Returns clap's error for `--help` and `--version`, which print on standard output, and for each refusal of
  /// [`Self::parse_from`], which prints on standard error.
  pub fn parse() -> Result<Self, clap::Error> {
    Self::parse_from(std::env::args_os())
  }

  /// Reads command line `words`, starting with the program's name, into its plan.
  ///
  /// # Errors
  ///
  /// Returns clap's error for an unknown verb, option or value, and for values that `GameLaunchPlan::read` refuses,
  /// with its reason and the usage.
  pub fn parse_from<I, T>(words: I) -> Result<Self, clap::Error>
  where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
  {
    Self::read(GameArguments::try_parse_from(words)?)
      .map_err(|refusal| GameArguments::command().error(ErrorKind::ArgumentConflict, refusal))
  }
}

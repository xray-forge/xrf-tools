use std::ffi::OsString;

use clap::error::ErrorKind;
use clap::{CommandFactory, Parser};

use crate::arguments::game_arguments::GameArguments;
use crate::launch::game_launch_answer::GameLaunchAnswer;
use crate::launch::game_launch_run::GameLaunchRun;

/// What the game's command line asks for, read once by [`Self::parse`] and judged in one place
/// (`GameLaunchPlan::read`), so options that cannot go together are refused before anything of a run starts. What it
/// names on disk (a save, a recording's header) is read once the run starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameLaunchPlan {
  /// Something the build answers by itself.
  Answer(GameLaunchAnswer),
  /// A run on a game tree.
  Run(GameLaunchRun),
}

impl GameLaunchPlan {
  /// Reads the process's command line into its plan.
  ///
  /// # Errors
  ///
  /// Returns clap's error for `--help` and `--version`, which print on standard output, and for a command line refused
  /// as [`Self::parse_from`] refuses one, which prints on standard error.
  pub fn parse() -> Result<Self, clap::Error> {
    Self::parse_from(std::env::args_os())
  }

  /// Reads command line `words`, the program's name first, into its plan.
  ///
  /// # Errors
  ///
  /// Returns clap's error for a verb or an option the game does not take, an option its verb does not take or a value
  /// it does not read, and for values that cannot go together (`GameLaunchPlan::read`), its reason written as clap
  /// writes its own, with the usage.
  pub fn parse_from<I, T>(words: I) -> Result<Self, clap::Error>
  where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
  {
    Self::read(GameArguments::try_parse_from(words)?)
      .map_err(|refusal| GameArguments::command().error(ErrorKind::ArgumentConflict, refusal))
  }
}

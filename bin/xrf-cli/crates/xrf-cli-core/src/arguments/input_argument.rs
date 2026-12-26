use std::path::PathBuf;

use clap::{Arg, ArgMatches, Command, value_parser};

/// Positional argument of a [`CommandInput`](crate::command::CommandInput), and its reader.
///
/// A command declares its input through `GenericCommand::input` and reads the path back here.
pub struct InputArgument;

impl InputArgument {
  pub const ID: &'static str = "input";
  const VALUE_NAME: &'static str = "path";

  /// Declares a required path on `command`; `help` says what it names.
  pub fn declare(command: Command, help: String) -> Command {
    command.arg(Self::create(help))
  }

  /// Declares one or more required paths on `command`, kept in the order given; `help` says what they name.
  pub(crate) fn declare_many(command: Command, help: String) -> Command {
    command.arg(Self::create(help).num_args(1..))
  }

  /// Declares an optional path on `command`; `help` says what it names.
  ///
  /// An `ArgGroup` the command declares decides when the path is needed.
  pub(crate) fn declare_optional(command: Command, help: String) -> Command {
    command.arg(Self::create(help).required(false))
  }

  /// Returns the path the command was given.
  pub fn of(matches: &ArgMatches) -> &PathBuf {
    matches
      .get_one::<PathBuf>(Self::ID)
      .expect("Expected the required input path")
  }

  /// Returns the path the command was given, if any.
  pub fn optional_of(matches: &ArgMatches) -> Option<&PathBuf> {
    matches.get_one::<PathBuf>(Self::ID)
  }

  /// Returns the paths the command was given, in order.
  pub fn list_of(matches: &ArgMatches) -> Vec<&PathBuf> {
    matches
      .get_many::<PathBuf>(Self::ID)
      .expect("Expected at least one input path")
      .collect()
  }

  /// Creates the argument shared by every declaration.
  fn create(help: String) -> Arg {
    Arg::new(Self::ID)
      .help(help)
      .value_name(Self::VALUE_NAME)
      .required(true)
      .value_parser(value_parser!(PathBuf))
  }
}

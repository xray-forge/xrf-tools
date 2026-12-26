use clap::Command;

use crate::arguments::{InputArgument, XrayRootsArguments};

/// Input of a command, declared as its one positional argument: `archive pack <path>`, not
/// `archive pack --path <path>`.
///
/// Selectors, modes and second inputs are named flags the command declares itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandInput {
  /// No path, as for `docs generate`.
  None,
  /// One required path with its help, read back with [`InputArgument::of`].
  Path(String),
  /// One path that a named flag can replace, read back with [`InputArgument::optional_of`].
  ///
  /// The command declares an `ArgGroup` that requires one of the two.
  OptionalPath(String),
  /// One or more paths, each read separately, as a formatter takes files and directories; read back with
  /// [`InputArgument::list_of`].
  Paths(String),
  /// One or more roots layered into one tree, earlier first, with `--source` and `--prefix`; read back with
  /// [`XrayRootsArguments::of`].
  Roots {
    /// Help saying what a root holds.
    help: String,
    /// Help saying what a prefix limits the tree to.
    prefix_help: String,
  },
}

impl CommandInput {
  /// Creates an input of one required path; `help` says what it names.
  pub fn path(help: impl Into<String>) -> Self {
    Self::Path(help.into())
  }

  /// Creates an input of one path that a named flag can replace; `help` says what it names.
  pub fn optional_path(help: impl Into<String>) -> Self {
    Self::OptionalPath(help.into())
  }

  /// Creates an input of one or more separate paths; `help` says what they name.
  pub fn paths(help: impl Into<String>) -> Self {
    Self::Paths(help.into())
  }

  /// Creates an input of layered roots; `help` says what a root holds and `prefix_help` what a prefix limits it to.
  pub fn roots(help: impl Into<String>, prefix_help: impl Into<String>) -> Self {
    Self::Roots {
      help: help.into(),
      prefix_help: prefix_help.into(),
    }
  }

  /// Declares this input on `command`; call it before declaring the other arguments.
  pub fn declare(self, command: Command) -> Command {
    match self {
      Self::None => command,
      Self::Path(help) => InputArgument::declare(command, help),
      Self::OptionalPath(help) => InputArgument::declare_optional(command, help),
      Self::Paths(help) => InputArgument::declare_many(command, help),
      Self::Roots { help, prefix_help } => XrayRootsArguments::declare(command, help, prefix_help),
    }
  }
}

use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};

/// `--dest` and `--force` arguments of a packed-file command that writes a file.
pub(crate) struct PackedFileArguments;

impl PackedFileArguments {
  const DEST: &'static str = "dest";
  const FORCE: &'static str = "force";

  /// Declares a required `--dest`, described by `dest_help`, on `command`.
  pub(crate) fn declare_dest(command: Command, dest_help: String) -> Command {
    command.arg(
      Arg::new(Self::DEST)
        .help(dest_help)
        .short('d')
        .long(Self::DEST)
        .required(true)
        .value_parser(value_parser!(PathBuf)),
    )
  }

  /// Declares `--force` on `command`, which lets it replace an existing `--dest`.
  pub(crate) fn declare_force(command: Command) -> Command {
    command.arg(
      Arg::new(Self::FORCE)
        .help("Replace the destination when it is already there, once the new one is ready")
        .short('f')
        .long(Self::FORCE)
        .action(ArgAction::SetTrue),
    )
  }

  /// Returns the path the command writes to.
  pub(crate) fn dest_of(matches: &ArgMatches) -> &PathBuf {
    matches
      .get_one::<PathBuf>(Self::DEST)
      .expect("Expected a destination to be provided")
  }

  /// Returns whether the command may replace its destination.
  pub(crate) fn is_forced(matches: &ArgMatches) -> bool {
    matches.try_get_one::<bool>(Self::FORCE).ok().flatten() == Some(&true)
  }
}

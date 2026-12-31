use std::path::Path;

use clap::{Arg, ArgAction, ArgMatches, Command};
use xrf_error::XrfResult;
use xrf_fs::{HostFileIdentity, WrittenFiles};

/// `--force` flag of a command that edits one file, in place or into another.
///
/// Editing in place needs no flag, since the caller named that file as the one to change.
pub struct EditForceArgument;

impl EditForceArgument {
  pub const NAME: &'static str = "force";

  /// Declares `-f/--force` on `command`, which has a `--dest`.
  pub fn declare(command: Command) -> Command {
    command.arg(
      Arg::new(Self::NAME)
        .help("Overwrite an existing file at --dest. Not needed when that is the source file itself")
        .short('f')
        .long(Self::NAME)
        .action(ArgAction::SetTrue),
    )
  }

  /// Refuses an unforced run when `destination` is an existing file other than `source`.
  ///
  /// # Errors
  ///
  /// Returns an already-exists error naming the file, or an IO error when either path cannot be inspected.
  pub fn ensure_free(matches: &ArgMatches, source: &Path, destination: &Path) -> XrfResult {
    if HostFileIdentity::is_same_file(source, destination)? {
      return Ok(());
    }

    WrittenFiles::of_path(destination).ensure_free(matches.get_flag(Self::NAME))
  }
}

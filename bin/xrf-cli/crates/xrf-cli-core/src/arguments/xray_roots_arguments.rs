use std::path::PathBuf;

use clap::builder::PossibleValue;
use clap::{Arg, ArgMatches, Command, value_parser};
use xrf_error::XrfResult;
use xrf_vfs::{XrayMountMode, XrayRoots};

use crate::arguments::InputArgument;

/// Roots a command reads as its positional input, with `--source` and `--prefix`.
///
/// Several roots are layered, the first searched first, as in the editor.
pub struct XrayRootsArguments;

impl XrayRootsArguments {
  const SOURCE: &'static str = "source";
  const PREFIX: &'static str = "prefix";

  /// Declares the roots, `--source` and `--prefix` on `command`.
  ///
  /// `path_help` says what a root holds and `prefix_help` what a prefix limits the roots to. By default a root is read
  /// as the installation that contains it.
  pub fn declare(command: Command, path_help: String, prefix_help: String) -> Command {
    let command: Command = InputArgument::declare_many(command, path_help);

    Self::declare_source(command, XrayMountMode::ContainingInstallation).arg(
      Arg::new(Self::PREFIX)
        .help(prefix_help)
        .long(Self::PREFIX)
        .value_parser(value_parser!(String)),
    )
  }

  /// Declares only `--source`, defaulting to `default`, for a command that declares its roots itself.
  pub fn declare_source(command: Command, default: XrayMountMode) -> Command {
    command.arg(
      Arg::new(Self::SOURCE)
        .help("How to read the path")
        .long(Self::SOURCE)
        .default_value(default.as_str())
        .value_parser(
          XrayMountMode::ALL.map(|mode| PossibleValue::new(mode.as_str()).help(Self::get_source_help(mode))),
        ),
    )
  }

  fn get_source_help(mode: XrayMountMode) -> &'static str {
    match mode {
      XrayMountMode::Auto => "An installation if the path declares one, or else a directory",
      XrayMountMode::Directory => "A directory, even if the path declares an installation",
      XrayMountMode::Volumes => "Every archive volume beneath the path",
      XrayMountMode::Installation => "An installation, which the path must declare",
      XrayMountMode::ContainingInstallation => "The nearest installation at or above the path",
    }
  }

  /// Returns the roots to read, in layering order.
  ///
  /// # Errors
  ///
  /// Returns an error when `--source` names no mount mode.
  pub fn of(matches: &ArgMatches) -> XrfResult<XrayRoots> {
    Ok(XrayRoots::from_paths(
      InputArgument::list_of(matches).into_iter().cloned(),
      Self::source_of(matches)?,
    ))
  }

  /// Returns the only path when it names a file.
  ///
  /// A VFS mounts directories only, so a command that also reads a single source file checks this before [`Self::of`].
  pub fn single_file_of(matches: &ArgMatches) -> Option<&PathBuf> {
    match InputArgument::list_of(matches).as_slice() {
      [path] if path.is_file() => Some(path),
      _ => None,
    }
  }

  /// Returns the mount mode of every path.
  ///
  /// # Errors
  ///
  /// Returns an error when `--source` names no mount mode.
  pub fn source_of(matches: &ArgMatches) -> XrfResult<XrayMountMode> {
    XrayMountMode::try_from(
      matches
        .get_one::<String>(Self::SOURCE)
        .expect("Expected source mode to default")
        .as_str(),
    )
  }

  /// Returns the logical subtree the command is limited to, if any.
  pub fn prefix_of(matches: &ArgMatches) -> Option<&str> {
    matches.get_one::<String>(Self::PREFIX).map(String::as_str)
  }
}

//! Arguments that name one compiled level.

use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgGroup, ArgMatches, Command, value_parser};
use xrf_cli_core::arguments::{InputArgument, XrayRootsArguments};
use xrf_cli_core::command::CommandInput;
use xrf_error::{XrfError, XrfResult};
use xrf_vfs::{XrayMountMode, XrayRoots, XraySearch};

use crate::level_assets::LevelAssets;

/// Compiled level named by its directory, or by name among an installation's levels.
pub(crate) struct LevelSelection {
  path: Option<PathBuf>,
  roots: Vec<PathBuf>,
  source: XrayMountMode,
  name: Option<String>,
}

impl LevelSelection {
  /// Returns the optional input: the level directory, left out when `--root` is given.
  pub(crate) fn input() -> CommandInput {
    CommandInput::optional_path("Path to a compiled level directory, the one holding `level` and `level.geom`")
  }

  /// Declares `--root`, `--level` and `--source` on `command`, which takes either the input or `--root`.
  pub(crate) fn declare(command: Command) -> Command {
    let command: Command = command
      .arg(
        Arg::new("root")
          .help("Root holding an installation's levels. Repeat to layer roots, highest priority first")
          .short('r')
          .long("root")
          .action(ArgAction::Append)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("level")
          .help("Name of the level to read from the mounted roots, as `levels` knows it")
          .short('l')
          .long("level")
          .requires("root")
          .value_parser(value_parser!(String)),
      )
      .group(
        ArgGroup::new("selection")
          .args([InputArgument::ID, "root"])
          .required(true),
      );

    // Auto mode reads an installation with its archives and a bare tree as it is.
    XrayRootsArguments::declare_source(command, XrayMountMode::Auto)
  }

  /// Reads the selection from parsed arguments.
  ///
  /// # Errors
  ///
  /// Returns an error when the source mode is not one a root can be mounted in.
  pub(crate) fn of(matches: &ArgMatches) -> XrfResult<Self> {
    Ok(Self {
      name: matches.get_one::<String>("level").cloned(),
      path: InputArgument::optional_of(matches).cloned(),
      roots: matches
        .get_many::<PathBuf>("root")
        .map(|values| values.cloned().collect())
        .unwrap_or_default(),
      source: XrayRootsArguments::source_of(matches)?,
    })
  }

  /// Opens the selected level, mounting the roots when it is named among them.
  ///
  /// # Errors
  ///
  /// Returns an error when the roots cannot be mounted, no level was named among them, or the named one holds no
  /// `level` file.
  pub(crate) fn open(&self) -> XrfResult<LevelAssets> {
    if let Some(path) = &self.path {
      return Ok(LevelAssets::open_directory(path));
    }

    let search: XraySearch = XrayRoots::from_paths(self.roots.iter().cloned(), self.source)
      .to_search_plan()?
      .open()?;
    let name: &String = self
      .name
      .as_ref()
      .ok_or_else(|| Self::new_name_required_error(&search))?;

    LevelAssets::open_asset(search, name)
  }

  /// Creates the error for roots given without `--level`, which lists the levels they hold.
  fn new_name_required_error(search: &XraySearch) -> XrfError {
    match LevelAssets::list_names(search) {
      Ok(names) if names.is_empty() => {
        XrfError::not_found("The mounted roots hold no levels, so none can be named with --level")
      }
      Ok(names) => XrfError::invalid(format!(
        "Expected --level naming one of the {} the mounted roots hold: {}",
        names.len(),
        names.join(", ")
      )),
      Err(error) => error,
    }
  }
}

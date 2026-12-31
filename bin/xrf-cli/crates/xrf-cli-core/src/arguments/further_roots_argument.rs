use std::path::{Path, PathBuf};

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;
use xrf_vfs::{XrayMountMode, XraySearch, XraySearchPlan};

/// `--root` flag of a command whose input is one game data tree, for the roots that lie under it.
pub struct FurtherRootsArgument;

impl FurtherRootsArgument {
  const NAME: &'static str = "root";

  /// Declares `--root` on `command`; `contents` says what the roots are searched for.
  pub fn declare(command: Command, contents: &str) -> Command {
    command.arg(
      Arg::new(Self::NAME)
        .help(format!(
          "Root to search for {contents}, after the input's own tree. Repeatable"
        ))
        .long(Self::NAME)
        .action(ArgAction::Append)
        .value_parser(value_parser!(PathBuf)),
    )
  }

  /// Returns the roots in the order given.
  pub fn of(matches: &ArgMatches) -> Vec<PathBuf> {
    matches
      .get_many::<PathBuf>(Self::NAME)
      .map(|values| values.cloned().collect())
      .unwrap_or_default()
  }

  /// Opens a search of the directory `tree`, if the input lies in one, then of each of `roots`.
  ///
  /// # Errors
  ///
  /// Returns an error when a root is not there, or an archive of one does not open, whose files would seem missing.
  pub fn open_search(tree: Option<&Path>, roots: &[PathBuf]) -> XrfResult<XraySearch> {
    let mut plan: XraySearchPlan = XraySearchPlan::new();

    if let Some(tree) = tree {
      plan = plan.with_root_mode("tree", tree, XrayMountMode::Directory)?;
    }

    for root in roots {
      if !root.exists() {
        return Err(XrfError::not_found(format!(
          "No root to search at {}",
          format_path(root)
        )));
      }

      plan = plan.with_root(root.display().to_string(), root)?;
    }

    let search: XraySearch = plan.open()?;

    match search.list_skipped_sources().first() {
      Some(skipped) => Err(XrfError::invalid(format!(
        "{} does not open: {}",
        format_path(&skipped.path),
        skipped.reason
      ))),
      None => Ok(search),
    }
  }
}

use std::sync::Arc;

use clap::{ArgMatches, Command};
use xrf_cli_core::arguments::{InputArgument, LtxDialectArgument, XrayRootsArguments};
use xrf_error::XrfResult;
use xrf_icon_renderer::{ItemTree, ModelFiles};
use xrf_vfs::{XrayMountMode, XrayRoots, XrayVfsHost};

/// The tree whose items a command draws: its roots, and the dialect its configs resolve under.
pub(crate) struct ItemTreeArguments;

impl ItemTreeArguments {
  pub(crate) fn declare(command: Command) -> Command {
    LtxDialectArgument::declare(XrayRootsArguments::declare_source(
      command,
      XrayMountMode::ContainingInstallation,
    ))
  }

  /// Opens the roots given and reads the items they declare.
  ///
  /// # Errors
  ///
  /// Returns an error when a root does not open, or its configs do not resolve.
  pub(crate) fn open(matches: &ArgMatches) -> XrfResult<ItemTree> {
    ItemTree::read(
      ModelFiles::open(
        Arc::new(XrayVfsHost::default()),
        XrayRoots::from_paths(
          InputArgument::list_of(matches).into_iter().cloned(),
          XrayRootsArguments::source_of(matches)?,
        ),
      )?,
      LtxDialectArgument::of(matches),
    )
  }
}

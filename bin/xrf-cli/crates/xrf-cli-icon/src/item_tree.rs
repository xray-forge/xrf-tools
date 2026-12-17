use std::sync::Arc;

use clap::ArgMatches;
use xrf_cli_core::arguments::{InputArgument, LtxDialectArgument, XrayRootsArguments};
use xrf_error::XrfResult;
use xrf_icon_renderer::ModelFiles;
use xrf_item::ItemList;
use xrf_ltx::LtxResolution;
use xrf_vfs::{XrayRoots, XrayVfsHost};

/// The tree a command draws the items of: its files, the configs declaring the items, and the items.
pub(crate) struct ItemTree {
  pub files: ModelFiles,
  pub configs: Arc<LtxResolution>,
  pub list: ItemList,
}

impl ItemTree {
  /// Opens the roots given and reads the items they declare.
  ///
  /// # Errors
  ///
  /// Returns an error when a root does not open, or its configs do not resolve.
  pub(crate) fn open(matches: &ArgMatches) -> XrfResult<Self> {
    let files: ModelFiles = ModelFiles::open(
      Arc::new(XrayVfsHost::default()),
      XrayRoots::from_paths(
        InputArgument::list_of(matches).into_iter().cloned(),
        XrayRootsArguments::source_of(matches)?,
      ),
    )?;
    let configs: Arc<LtxResolution> = ItemList::read_configs(
      files.get_search(),
      files.get_roots().describe(),
      LtxDialectArgument::of(matches),
    )?;
    let list: ItemList = ItemList::of_configs(&configs.ltx, files.get_search())?;

    Ok(Self { files, configs, list })
  }
}

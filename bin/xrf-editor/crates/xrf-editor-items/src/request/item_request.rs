use std::sync::Arc;

use serde::{Deserialize, Serialize};
use xrf_dltx::DltxDialect;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_icon_renderer::{ItemTree, ModelFiles};
use xrf_vfs::XrayRoots;

/// One item of a tree, with the way the tree's configs are read.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ItemRequest {
  pub roots: XrayRoots,
  /// Whether the configs resolve with the DLTX patch dialect.
  pub is_dltx: bool,
  /// Section that declares the item.
  pub section: String,
}

impl ItemRequest {
  /// Reads the items of the tree from the current files of `assets`.
  ///
  /// # Errors
  ///
  /// Returns an error when the roots cannot be opened or their configs do not resolve.
  pub(crate) fn read_tree(&self, assets: &AssetMountState) -> TauriResult<ItemTree> {
    ModelFiles::open(Arc::clone(assets.get_host()), self.roots.clone())
      .and_then(|files| ItemTree::read(files, DltxDialect::select(self.is_dltx)))
      .map_err(String::from)
  }
}

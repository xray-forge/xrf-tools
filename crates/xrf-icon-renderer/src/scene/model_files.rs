use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_vfs::{XrayRoots, XraySearch, XrayVfsHost};

/// The files models are drawn from: a tree's roots, as they stood when opened.
#[derive(Clone)]
pub struct ModelFiles {
  vfs: Arc<XrayVfsHost>,
  roots: XrayRoots,
  search: XraySearch,
}

impl ModelFiles {
  /// Opens `roots` through `vfs`.
  ///
  /// # Errors
  ///
  /// Returns an error when the roots cannot be opened.
  pub fn open(vfs: Arc<XrayVfsHost>, roots: XrayRoots) -> XrfResult<Self> {
    Ok(Self {
      search: vfs.search(&roots)?,
      roots,
      vfs,
    })
  }

  pub fn get_vfs(&self) -> &Arc<XrayVfsHost> {
    &self.vfs
  }

  pub fn get_roots(&self) -> &XrayRoots {
    &self.roots
  }

  pub fn get_search(&self) -> &XraySearch {
    &self.search
  }
}

use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_vfs::{XrayInputRecord, XrayRoots, XraySearch, XrayVfsHost};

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

  /// The same, whose search records every input read through it into `record`, so a write made from what was read
  /// can be refused where any of it has moved.
  pub fn with_recording(mut self, record: &XrayInputRecord) -> Self {
    self.search = self.search.with_recording(record);

    self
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

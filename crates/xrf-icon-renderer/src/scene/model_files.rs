use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_level_source::{SpawnVisualReader, SpawnVisuals};
use xrf_material_xray_import::XrayTextureScope;
use xrf_vfs::{XrayInputRecord, XrayRoots, XraySearch, XrayVfsHost};

/// File tree that models are read from, as it was when opened.
#[derive(Clone)]
pub struct ModelFiles {
  vfs: Arc<XrayVfsHost>,
  roots: XrayRoots,
  search: XraySearch,
  /// Reader that finds a visual as the game does, over `search`.
  visuals: Arc<SpawnVisualReader>,
}

impl ModelFiles {
  /// Opens `roots` through `vfs`.
  ///
  /// # Errors
  ///
  /// Returns an error when the roots cannot be opened.
  pub fn open(vfs: Arc<XrayVfsHost>, roots: XrayRoots) -> XrfResult<Self> {
    let search: XraySearch = vfs.search(&roots)?;

    Ok(Self {
      visuals: Self::create_reader(&search),
      search,
      roots,
      vfs,
    })
  }

  /// Records every input read through the search into `record`, so that a write based on them can be refused when one
  /// has changed.
  pub fn with_recording(mut self, record: &XrayInputRecord) -> Self {
    self.search = self.search.with_recording(record);
    self.visuals = Self::create_reader(&self.search);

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

  pub(crate) fn get_visuals(&self) -> &SpawnVisualReader {
    &self.visuals
  }

  fn create_reader(search: &XraySearch) -> Arc<SpawnVisualReader> {
    Arc::new(SpawnVisualReader::new(
      Arc::new(SpawnVisuals::new()),
      search.clone(),
      XrayTextureScope::shared(),
    ))
  }
}

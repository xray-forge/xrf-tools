use std::path::PathBuf;

use crate::derived_data_cache::DerivedDataCache;
use crate::derived_data_key::DerivedDataKey;

/// Derived data packaged with the application: a directory of entries named as an [`crate::AppCacheStore`] names them,
/// read and never written, holding what a build derived ahead of play so a first run reads it rather than deriving it.
/// Its files are no cache's, so no prune touches them.
#[derive(Clone, Debug)]
pub(crate) struct PackagedDerivedData {
  directory: PathBuf,
}

impl PackagedDerivedData {
  pub(crate) fn new(directory: PathBuf) -> Self {
    Self { directory }
  }
}

/// Reads each key's entry; keeps nothing it is handed.
impl DerivedDataCache for PackagedDerivedData {
  fn get(&self, key: DerivedDataKey) -> Option<Vec<u8>> {
    let entry: String = key.format_entry();
    let bytes: Vec<u8> = xrf_fs::read(self.directory.join(&entry)).ok()?;

    log::info!("Read the packaged '{entry}' ({} bytes)", bytes.len());

    Some(bytes)
  }

  fn put(&self, _key: DerivedDataKey, _bytes: &[u8]) {}
}

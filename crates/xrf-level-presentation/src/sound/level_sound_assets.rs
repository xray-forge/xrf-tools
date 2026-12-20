use std::hash::{Hash, Hasher};
use std::sync::Arc;

use xrf_audio::AudioAssetSource;
use xrf_error::XrfResult;
use xrf_hash::FxHasher;
use xrf_vfs::{XrayInputAnswer, XrayRoots, XraySearch, XrayVfsHost};

use crate::sound::LevelSoundFiles;

/// Sound source of a shown level: its roots, read through the shared VFS host.
pub(crate) struct LevelSoundAssets {
  host: Arc<XrayVfsHost>,
  roots: XrayRoots,
  /// Key separating its sounds from other roots': the roots alone, since sounds come from the shared tree only, so the
  /// levels over one tree share them.
  scope: String,
}

impl LevelSoundAssets {
  pub(crate) fn new(host: Arc<XrayVfsHost>, roots: XrayRoots, scope: String) -> Self {
    Self { host, roots, scope }
  }
}

impl AudioAssetSource for LevelSoundAssets {
  fn get_sound_scope(&self) -> &str {
    &self.scope
  }

  /// Returns a hash of the file's current source and revision, which changes on edit, add or remove. `None` when the
  /// roots cannot be searched or the reference is not a path.
  fn get_sound_version(&self, reference: &str) -> Option<u64> {
    let search: XraySearch = self
      .host
      .search(&self.roots)
      .inspect_err(|error| log::warn!("The sound '{reference}' cannot be versioned: {error}"))
      .ok()?;
    let answer: XrayInputAnswer = search.answer_file(&LevelSoundFiles::resolve_path(reference))?;
    let mut hasher: FxHasher = FxHasher::default();

    answer.hash(&mut hasher);

    Some(hasher.finish())
  }

  fn read_sound(&self, reference: &str) -> XrfResult<Option<Vec<u8>>> {
    let search: XraySearch = self.host.search(&self.roots)?;

    match search.find(&LevelSoundFiles::resolve_path(reference))? {
      Some(asset) => search.read_asset(&asset).map(Some),
      None => Ok(None),
    }
  }
}

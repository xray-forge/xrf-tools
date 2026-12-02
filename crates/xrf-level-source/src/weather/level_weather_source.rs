use xrf_environment::EnvironmentCatalog;
use xrf_error::XrfResult;
use xrf_level::DetailModel;
use xrf_material::XrayTextureScope;
use xrf_vfs::XraySearch;

use crate::parts::LevelTextureReference;

/// Context the open level's cycles are read against: the game catalog and the level's texture lookup.
pub struct LevelWeatherSource<'a> {
  pub catalog: &'a EnvironmentCatalog,
  pub search: &'a XraySearch,
  pub scope: XrayTextureScope,
}

impl LevelWeatherSource<'_> {
  /// Locates a keyframe texture as the level locates its own.
  pub fn locate(&self, reference: &str) -> LevelTextureReference {
    LevelTextureReference::locate(&self.scope, self.search, reference.to_owned())
  }

  /// Reads a weather detail model by logical path.
  ///
  /// # Errors
  ///
  /// Returns an error when the model is missing from the roots or unreadable.
  pub fn read_model(&self, logical_path: &str) -> XrfResult<DetailModel> {
    self.search.read(logical_path).and_then(DetailModel::read_from_bytes)
  }
}

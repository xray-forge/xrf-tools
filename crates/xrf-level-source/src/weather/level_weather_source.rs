use xray_level::DetailModel;
use xrf_environment::EnvironmentCatalog;
use xrf_error::XrfResult;
use xrf_material_xray_import::XrayTextureScope;
use xrf_vfs::XraySearch;

use crate::parts::LevelTextureReference;

/// Game catalog and texture lookup the open level's cycles are read with.
pub struct LevelWeatherSource<'a> {
  pub catalog: &'a EnvironmentCatalog,
  pub search: &'a XraySearch,
  pub scope: XrayTextureScope,
}

impl LevelWeatherSource<'_> {
  /// Locates a keyframe texture in the level's texture scope.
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

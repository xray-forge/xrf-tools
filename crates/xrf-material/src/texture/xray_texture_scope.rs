use xrf_error::XrfResult;
use xrf_vfs::{XrayAssetType, XrayLogicalPath, XrayResolution, XraySearch};

use crate::material::XrayBumpNaming;

/// Places the renderer looks for a texture and its descriptor: the shared tree, and inside a level also its own
/// directory, the engine's `$level$` (`IGame_Persistent::Level_Set`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct XrayTextureScope {
  level: Option<XrayLogicalPath>,
}

impl XrayTextureScope {
  /// Creates the scope outside any level, the shared tree alone.
  pub fn shared() -> Self {
    Self { level: None }
  }

  /// Creates the scope of the level whose files are under `directory`.
  pub fn of_level(directory: XrayLogicalPath) -> Self {
    Self { level: Some(directory) }
  }

  /// Returns the directory of the level, or `None` outside a level.
  pub fn get_level(&self) -> Option<&XrayLogicalPath> {
    self.level.as_ref()
  }

  /// Resolves a texture as `texture_load` does: in the level first, then in the shared tree (`Texture.cpp`).
  pub fn resolve_texture(&self, search: &XraySearch, reference: &str) -> XrfResult<XrayResolution> {
    match self.find_beside_level(search, XrayAssetType::Dds, reference) {
      Some(beside) => Ok(beside),
      None => search.resolve(XrayAssetType::Dds, reference),
    }
  }

  /// Returns the logical path of a texture found by [`Self::resolve_texture`], or `None` when it is missing or the
  /// search rejects the reference.
  pub fn locate_texture(&self, search: &XraySearch, reference: &str) -> Option<String> {
    self
      .resolve_texture(search, reference)
      .ok()?
      .get_asset()
      .map(|asset| asset.get_logical_path().as_str().to_owned())
  }

  /// Resolves one texture of a bump pair as `texture_load` does, with `fallback` in its place when it is missing.
  ///
  /// A `_bump` name that the shared tree lacks gets the dummy, even when the level has a copy.
  pub(crate) fn resolve_bump_input(
    &self,
    search: &XraySearch,
    reference: &str,
    fallback: &str,
  ) -> XrfResult<XrayResolution> {
    let shared: XrayResolution = search.resolve_with_fallback(XrayAssetType::Dds, reference, fallback)?;

    if XrayBumpNaming::carries_marker(reference) && !matches!(shared, XrayResolution::Resolved { .. }) {
      return Ok(shared);
    }

    Ok(
      self
        .find_beside_level(search, XrayAssetType::Dds, reference)
        .unwrap_or(shared),
    )
  }

  /// Finds a file of the level by its reference; `None` outside a level, for an invalid reference, or when the level
  /// has no such file.
  pub(crate) fn find_beside_level(
    &self,
    search: &XraySearch,
    asset_type: XrayAssetType,
    reference: &str,
  ) -> Option<XrayResolution> {
    search
      .locate_beside(self.level.as_ref()?, asset_type, reference)
      .ok()
      .filter(|resolution| matches!(resolution, XrayResolution::Resolved { .. }))
  }
}

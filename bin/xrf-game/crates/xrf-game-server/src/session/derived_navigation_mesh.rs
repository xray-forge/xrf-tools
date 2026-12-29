use std::borrow::Cow;

use xrf_cache::{DerivedData, DerivedDataKey};
use xrf_error::XrfResult;
use xrf_game_xray_world_import::XrayWorldImport;
use xrf_navigation_mesh::{NavigationMesh, NavigationMeshBuilder, WalkableHeightfield};

/// Navigation mesh of a level's AI map.
pub(crate) struct DerivedNavigationMesh<'a> {
  /// Name of the level in the log.
  pub(crate) level_name: &'a str,
  /// Bytes of the AI map.
  pub(crate) map: &'a [u8],
}

impl DerivedNavigationMesh<'_> {
  /// Cache bucket of the navigation meshes.
  const BUCKET: &'static str = "navigation";
}

impl DerivedData for DerivedNavigationMesh<'_> {
  type Value = NavigationMesh;

  fn get_label(&self) -> String {
    format!("the navigation mesh of '{}'", self.level_name)
  }

  fn get_key(&self) -> XrfResult<DerivedDataKey> {
    Ok(DerivedDataKey::of(
      Self::BUCKET,
      &[
        &NavigationMeshBuilder::REVISION.to_le_bytes(),
        &XrayWorldImport::AI_MAP_REVISION.to_le_bytes(),
        self.map,
      ],
    ))
  }

  fn restore(&self, bytes: Vec<u8>) -> XrfResult<NavigationMesh> {
    NavigationMesh::restore_state(&bytes)
  }

  fn derive(&self) -> XrfResult<NavigationMesh> {
    let ground: WalkableHeightfield = XrayWorldImport::read_ai_map(self.map.to_vec())?;

    NavigationMeshBuilder::build(&ground)
  }

  fn save<'a>(&self, value: &'a NavigationMesh) -> XrfResult<Cow<'a, [u8]>> {
    Ok(Cow::Owned(value.save_state()))
  }
}

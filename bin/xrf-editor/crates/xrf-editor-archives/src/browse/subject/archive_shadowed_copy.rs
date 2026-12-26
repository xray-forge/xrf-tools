use serde::Serialize;
use xrf_vfs::{XrayAssetContainer, XrayShadowedCopy};

/// Copy of an engine path that no lookup reaches.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveShadowedCopy {
  /// Location of this copy: a file on disk, or an entry of a volume.
  pub container: XrayAssetContainer,
  /// Unpacked size in bytes, as recorded by the mount that holds this copy.
  pub size_real: u64,
}

impl From<XrayShadowedCopy> for ArchiveShadowedCopy {
  fn from(copy: XrayShadowedCopy) -> Self {
    Self {
      container: copy.asset.into_container(),
      size_real: copy.size,
    }
  }
}

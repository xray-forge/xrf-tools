use std::path::Path;

use serde::Serialize;
use xrf_dds::{DdsFile, DdsMetadata};
use xrf_vfs::{XrayAsset, XraySearch};

use crate::assets::AssetTextureShape;

/// Size and header facts of a located texture file.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetTextureDescriptor {
  /// File size in bytes, which is also the upload size of a block-compressed texture.
  pub size: u64,
  /// Header facts, absent when the bytes are not a readable DDS.
  pub shape: Option<AssetTextureShape>,
}

impl AssetTextureDescriptor {
  /// Describes a located texture, or returns `None` when its bytes cannot be read.
  ///
  /// A loose file costs only a header read. An archived entry is unpacked whole.
  pub fn describe(search: &XraySearch, asset: &XrayAsset) -> Option<Self> {
    match asset.to_physical_path() {
      Some(path) => Self::describe_path(&path),
      None => Some(Self::of_bytes(&search.read_asset(asset).ok()?)),
    }
  }

  /// Describes a texture file already in memory.
  pub fn of_bytes(bytes: &[u8]) -> Self {
    Self {
      size: bytes.len() as u64,
      shape: AssetTextureShape::of_bytes(bytes),
    }
  }

  /// Describes a texture file by path, without a mount.
  pub fn describe_path(path: &Path) -> Option<Self> {
    let metadata: Option<DdsMetadata> = DdsFile::read_metadata_from_path(path).ok();

    Some(Self {
      size: match &metadata {
        Some(metadata) => metadata.file_size,
        None => xrf_fs::metadata(path).ok()?.len(),
      },
      shape: metadata.as_ref().map(AssetTextureShape::from),
    })
  }
}

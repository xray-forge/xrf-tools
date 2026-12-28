use serde::Serialize;
use xray_thm::ThmBumpChunk;
use xrf_vfs::XrayAssetType;

use crate::describe::description::ArchiveReference;
use crate::describe::source::ArchiveDescribeSource;

/// Bump declaration of a texture descriptor, `THM_CHUNK_BUMP`.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveThmBump {
  pub mode_label: String,
  pub mode: u32,
  /// Height the bump generator uses; never read at runtime.
  pub virtual_height: f32,
  /// Bump texture, absent when the chunk names none.
  pub texture: Option<ArchiveReference>,
  /// Whether the engine resolves the texture: the mode uses a bump and the name is not empty.
  pub is_used: bool,
}

impl ArchiveThmBump {
  /// Describes the bump chunk and resolves its texture.
  pub fn of(source: &ArchiveDescribeSource<'_>, bump: &ThmBumpChunk) -> Self {
    Self {
      mode_label: bump.mode.label(),
      mode: bump.mode.into(),
      virtual_height: bump.virtual_height,
      texture: (!bump.name.is_empty()).then(|| ArchiveReference::resolve(source, XrayAssetType::Dds, &bump.name)),
      is_used: bump.is_used(),
    }
  }
}

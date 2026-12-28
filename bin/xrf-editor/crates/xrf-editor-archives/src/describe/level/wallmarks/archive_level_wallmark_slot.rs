use serde::Serialize;
use xray_level::LevelWallmarkSlot;
use xrf_vfs::XrayAssetType;

use crate::describe::description::ArchiveReference;
use crate::describe::source::ArchiveDescribeSource;

/// One material of a level's baked decals.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveLevelWallmarkSlot {
  /// Blender of the decals, a definition in `shaders.xr`, so it is text and not a file reference.
  pub shader: String,
  /// Texture of the decals, absent for an empty slot, for which the exporter writes no names.
  pub texture: Option<ArchiveReference>,
  pub marks: usize,
  /// Number of vertices in the slot's decals.
  pub vertices: usize,
}

impl ArchiveLevelWallmarkSlot {
  /// Describes every slot of a level and resolves its texture.
  pub fn of_all(source: &ArchiveDescribeSource<'_>, slots: &[LevelWallmarkSlot]) -> Vec<Self> {
    slots.iter().map(|slot| Self::of(source, slot)).collect()
  }

  /// Describes one slot.
  fn of(source: &ArchiveDescribeSource<'_>, slot: &LevelWallmarkSlot) -> Self {
    Self {
      shader: slot.shader.clone(),
      texture: (!slot.texture.is_empty()).then(|| ArchiveReference::resolve(source, XrayAssetType::Dds, &slot.texture)),
      marks: slot.marks.len(),
      vertices: slot.marks.iter().map(|mark| mark.vertices.len()).sum(),
    }
  }
}

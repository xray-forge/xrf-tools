use serde::Serialize;
use xray_ppe::PpeColorMap;
use xrf_vfs::XrayAssetType;

use crate::describe::animation::ArchiveAnimationChannel;
use crate::describe::description::ArchiveReference;
use crate::describe::source::ArchiveDescribeSource;

/// Colour grading of an effect, stored only by version 2.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchivePpeColorMap {
  /// Gradient texture of the grading, absent when the effect names none.
  pub texture: Option<ArchiveReference>,
  /// Share of the graded colour mixed in over time.
  pub influence: ArchiveAnimationChannel,
  /// Whether the effect grades colours, which its texture name decides regardless of the influence.
  pub is_used: bool,
}

impl ArchivePpeColorMap {
  /// Describes the grading and resolves its gradient texture.
  pub fn of(source: &ArchiveDescribeSource<'_>, color_map: &PpeColorMap) -> Self {
    Self {
      texture: (!color_map.texture.is_empty())
        .then(|| ArchiveReference::resolve(source, XrayAssetType::Dds, &color_map.texture)),
      influence: ArchiveAnimationChannel::of(PpeColorMap::INFLUENCE_NAME, &color_map.influence),
      is_used: color_map.is_used(),
    }
  }
}

use serde::Serialize;

use crate::data::visual::bounds::visual_bounds::VisualBounds;
use crate::data::visual::geometry::visual_draw_range::VisualDrawRange;

/// Size, extent and draw ranges of one submesh's mesh.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VisualGeometry {
  pub vertex_count: u32,
  /// Number of indices in every detail level together.
  pub index_count: u32,
  /// Whether bones move the vertices.
  pub is_skinned: bool,
  /// Index range of every detail level, finest first and never empty.
  pub detail_levels: Vec<VisualDrawRange>,
  pub bounds: VisualBounds,
}

impl VisualGeometry {
  /// Returns the finest detail level, which is drawn by default.
  ///
  /// # Panics
  ///
  /// Panics when [`Self::detail_levels`] is empty, which packing never produces: a submesh without a valid finest level
  /// is skipped.
  pub fn get_default_level(&self) -> VisualDrawRange {
    self.detail_levels[0]
  }
}

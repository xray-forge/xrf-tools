use serde::Serialize;

use crate::data::visual::bounds::visual_bounds::VisualBounds;
use crate::data::visual::geometry::visual_draw_range::VisualDrawRange;
use crate::data::visual::geometry::visual_section::VisualSection;
use crate::data::visual::geometry::visual_skin::VisualSkin;

/// Buffer sections and draw ranges of one submesh.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VisualGeometry {
  pub vertex_count: u32,
  pub index_count: u32,
  pub positions: VisualSection,
  pub normals: VisualSection,
  /// Authored tangents, mirrored with the normals.
  pub tangents: VisualSection,
  /// Authored binormals, mirrored with the normals.
  pub binormals: VisualSection,
  pub uvs: VisualSection,
  pub indices: VisualSection,
  /// Skinning links, or `None` for geometry drawn as stored.
  pub skin: Option<VisualSkin>,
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

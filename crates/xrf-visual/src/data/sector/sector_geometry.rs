use crate::data::visual::geometry::visual_clusters::VisualClusters;
use crate::data::visual::geometry::visual_section::VisualSection;

/// Buffer sections of one packed sector mesh.
///
/// Positions are floats in renderer space. The other attributes keep the bytes of xrLC's 32-byte vertex, except the z
/// of each direction, which is negated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SectorGeometry {
  pub vertex_count: u32,
  pub index_count: u32,
  /// Three floats per vertex, in renderer space.
  pub positions: VisualSection,
  /// Four bytes per vertex: the normal's z, y and x in `D3DCOLOR` order, z negated, then the hemisphere term.
  pub normals: Option<VisualSection>,
  /// Four bytes per vertex: the authored tangent in the same order, then the low byte of the base `u`.
  pub tangents: Option<VisualSection>,
  /// Four bytes per vertex: the authored binormal in the same order, then the low byte of the base `v`.
  pub binormals: Option<VisualSection>,
  /// Base coordinate as xrLC quantised it, [`Self::uv_components`] shorts per vertex.
  pub uvs: Option<VisualSection>,
  /// Shorts per base coordinate: two (`SHORT2`, over 1024, extended by the low bytes), four for a tree (`SHORT4`, over
  /// 2048, then its wind terms), or zero without base coordinates.
  pub uv_components: u32,
  /// Lightmap coordinate: two shorts per vertex, over 32768.
  pub lightmap_uvs: Option<VisualSection>,
  /// Four bytes per vertex, the stored `D3DCOLOR`: baked light in blue, green, red order, then sun occlusion.
  ///
  /// A vertex whose declaration has no colour takes no baked light and full sun.
  pub colors: Option<VisualSection>,
  /// 32-bit indices, because a sector has more vertices than 16 bits address.
  pub indices: VisualSection,
  /// Clusters of every drawn range.
  pub clusters: VisualClusters,
}

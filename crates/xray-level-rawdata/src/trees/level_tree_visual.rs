use xray_object_rawdata::LevelVisualGeometry;
use xrf_math::Matrix4x4;

/// Tree visual of a sector, its geometry in its model's own space.
pub(crate) struct LevelTreeVisual {
  /// Index of its `MT_LOD` parent, if it has one.
  pub(crate) parent: Option<u32>,
  pub(crate) sector: u16,
  /// Vertex buffer, first vertex, index buffer and first index, which identify the model subdivision it draws.
  pub(crate) subdivision: [u32; 4],
  pub(crate) placement: Matrix4x4,
  pub(crate) geometry: LevelVisualGeometry,
}

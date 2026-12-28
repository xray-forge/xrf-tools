use xray_level::LevelGeomRange;

/// Place of one visual's packed geometry.
///
/// Its vertices and indices are in `level.geom`, its fast path's in `level.geomx`. For a progressive multi-use visual,
/// `slide_window` is the index of its windows in `level.geom`'s table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GeometryPackedVisual {
  pub vertices: LevelGeomRange,
  pub indices: LevelGeomRange,
  pub fast_vertices: Option<LevelGeomRange>,
  pub fast_indices: Option<LevelGeomRange>,
  pub slide_window: Option<u32>,
}

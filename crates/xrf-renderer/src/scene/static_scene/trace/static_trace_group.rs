use xrf_math::glam::{Mat4, Vec4};

use crate::scene::static_scene::trace::static_trace_geometry::StaticTraceGeometry;

/// Instanced mesh for ray tracing: its geometry, and the transforms of its places from `first_place` on.
#[derive(Clone, Debug)]
pub(crate) struct StaticTraceGroup {
  pub geometry: StaticTraceGeometry,
  pub first_place: u32,
  /// Transform of each place, as three rows of the linear part, each ending in the translation.
  pub transforms: Vec<[f32; 12]>,
}

impl StaticTraceGroup {
  /// Packs a matrix as three rows of its linear part, each ending in the translation.
  pub(crate) fn pack_transform(matrix: &Mat4) -> [f32; 12] {
    let rows: [Vec4; 3] = [matrix.row(0), matrix.row(1), matrix.row(2)];

    std::array::from_fn(|at| rows[at / 4][at % 4])
  }

  /// Unpacks a transform packed by [`Self::pack_transform`].
  pub(crate) fn unpack_transform(transform: &[f32; 12]) -> Mat4 {
    Mat4::from_cols(
      Vec4::new(transform[0], transform[4], transform[8], 0.0),
      Vec4::new(transform[1], transform[5], transform[9], 0.0),
      Vec4::new(transform[2], transform[6], transform[10], 0.0),
      Vec4::new(transform[3], transform[7], transform[11], 1.0),
    )
  }
}

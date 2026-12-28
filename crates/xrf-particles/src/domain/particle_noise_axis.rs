use xrf_math::simd::prelude::*;
use xrf_math::simd::{f32x4, i32x4};

/// `PN_SETUP`: positions of four points along one axis of the noise lattice.
#[derive(Clone, Copy)]
pub(crate) struct ParticleNoiseAxis<S: Simd> {
  /// Cell of each point, not yet wrapped into the tables.
  pub(crate) cells: [i32; 4],
  /// Offset of each point from its cell's near side, and from its far side.
  pub(crate) near: f32x4<S>,
  pub(crate) far: f32x4<S>,
}

impl<S: Simd> ParticleNoiseAxis<S> {
  #[inline(always)]
  pub(crate) fn new(simd: S, coordinates: f32x4<S>) -> Self {
    let shifted: f32x4<S> = coordinates + f32x4::splat(simd, 10_000.0);
    let cells: i32x4<S> = shifted.to_int_precise();
    let near: f32x4<S> = shifted - cells.to_float::<f32x4<S>>();

    Self {
      cells: cells.into(),
      near,
      far: near - f32x4::splat(simd, 1.0),
    }
  }

  /// Returns whether the four points are in one cell.
  #[inline(always)]
  pub(crate) fn is_shared(&self) -> bool {
    self.cells.iter().all(|cell| *cell == self.cells[0])
  }
}

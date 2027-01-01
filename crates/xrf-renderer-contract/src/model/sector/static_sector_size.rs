use std::iter::Sum;
use std::ops::Add;

/// Upper bound of the geometry of sectors, from which a scene sizes its buffers before the first of them arrives.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StaticSectorSize {
  /// Vertices of baked geometry.
  pub baked_vertices: u64,
  /// Vertices of the meshes that stand in many places, each mesh counted once a sector.
  pub mesh_vertices: u64,
  /// Indices of both.
  pub indices: u64,
}

impl Add for StaticSectorSize {
  type Output = Self;

  fn add(self, other: Self) -> Self {
    Self {
      baked_vertices: self.baked_vertices + other.baked_vertices,
      mesh_vertices: self.mesh_vertices + other.mesh_vertices,
      indices: self.indices + other.indices,
    }
  }
}

impl Sum for StaticSectorSize {
  fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
    iter.fold(Self::default(), Add::add)
  }
}

/// A level triangle a placement covers, which leaves the shells; ordered by the triangle.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct LevelInstanceClaim {
  /// The triangle, by its place in the index.
  pub(crate) triangle: u32,
  /// The object's mesh it lies on, by its place in the object's meshes.
  pub(crate) mesh: usize,
}

/// Level triangle taken by a placement, ordered by the triangle.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct LevelInstanceClaim {
  /// Index of the triangle in
  /// [`LevelInstanceTriangles`](crate::instance::level_instance_triangles::LevelInstanceTriangles).
  pub(crate) triangle: u32,
  /// Index of the object's mesh it lies on.
  pub(crate) mesh: usize,
}

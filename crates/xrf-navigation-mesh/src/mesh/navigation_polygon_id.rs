/// Id of a polygon: its place in the mesh, which another build of the same cells repeats.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct NavigationPolygonId(u32);

impl NavigationPolygonId {
  /// Creates the id of the polygon at `index`.
  pub(crate) const fn of_index(index: u32) -> Self {
    Self(index)
  }

  /// Returns the polygon's place in the mesh.
  pub const fn get_index(self) -> usize {
    self.0 as usize
  }
}

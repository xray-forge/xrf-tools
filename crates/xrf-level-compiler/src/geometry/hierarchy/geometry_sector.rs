/// Sector as the `level` file stores it (`CSector::Save`): its root in the visual tree and its portals.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeometrySector {
  /// Root node, by index into [`crate::geometry::hierarchy::geometry_hierarchy::GeometryHierarchy::nodes`].
  pub root: u32,
  /// Portals with this sector on either side, by ascending index into `build.prj`'s portals.
  pub portals: Vec<u16>,
}

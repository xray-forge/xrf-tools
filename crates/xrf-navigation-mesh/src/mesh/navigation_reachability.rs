use crate::mesh::navigation_link_kind::NavigationLinkKind;
use crate::mesh::navigation_mesh::NavigationMesh;
use crate::mesh::navigation_polygon_id::NavigationPolygonId;

/// Polygons of a [`NavigationMesh`] a creature gets to on foot, through portals and down drops, never across a
/// connection.
#[derive(Clone, Debug)]
pub struct NavigationReachability {
  is_reachable: Vec<bool>,
}

impl NavigationReachability {
  /// Finds what the main island of `mesh` leads to: of the parts no portal joins, the largest from above.
  pub fn of_main_island(mesh: &NavigationMesh) -> Self {
    let mut seen: Vec<bool> = vec![false; mesh.get_polygon_count()];
    let mut widest: f32 = 0.0;
    let mut main: Vec<NavigationPolygonId> = Vec::new();

    for id in mesh.get_polygon_ids() {
      let island: Vec<NavigationPolygonId> = Self::walk(mesh, vec![id], &mut seen, false);
      let area: f32 = island.iter().map(|id| mesh.get_polygon(*id).get_area()).sum();

      if area > widest {
        widest = area;
        main = island;
      }
    }

    let mut is_reachable: Vec<bool> = vec![false; mesh.get_polygon_count()];

    Self::walk(mesh, main, &mut is_reachable, true);

    Self { is_reachable }
  }

  /// Returns whether a creature gets to `id` on foot. A polygon of another mesh may answer for one of this.
  pub fn is_reachable(&self, id: NavigationPolygonId) -> bool {
    self.is_reachable.get(id.get_index()).copied().unwrap_or(false)
  }

  /// Walks on from the polygons in `open`, down drops too where `is_dropping`, and returns those not `seen` before.
  fn walk(
    mesh: &NavigationMesh,
    mut open: Vec<NavigationPolygonId>,
    seen: &mut [bool],
    is_dropping: bool,
  ) -> Vec<NavigationPolygonId> {
    let mut found: Vec<NavigationPolygonId> = Vec::new();

    while let Some(id) = open.pop() {
      if std::mem::replace(&mut seen[id.get_index()], true) {
        continue;
      }

      let drops = mesh
        .get_polygon(id)
        .get_links()
        .iter()
        .filter(|link| is_dropping && link.kind == NavigationLinkKind::Drop)
        .map(|link| link.polygon);

      found.push(id);
      open.extend(mesh.get_polygon(id).get_portals().iter().map(|portal| portal.polygon));
      open.extend(drops);
    }

    found
  }
}

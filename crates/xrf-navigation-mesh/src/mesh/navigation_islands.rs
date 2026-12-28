use xrf_collections::HashSet;

use crate::mesh::island_drop::IslandDrop;
use crate::mesh::navigation_link_kind::NavigationLinkKind;
use crate::mesh::navigation_mesh::NavigationMesh;
use crate::mesh::navigation_polygon::NavigationPolygon;
use crate::mesh::navigation_polygon_id::NavigationPolygonId;

/// Islands of a mesh, the parts no portal joins, and the drops between them.
///
/// They tell without a search whether any way leads to a place. A portal always has one back, so all of an island leads
/// to all of it.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct NavigationIslands {
  /// Island of each polygon, numbered from the largest as seen from above.
  of_polygons: Vec<u32>,
  /// Drops that leave their island, sorted, one for each two islands.
  drops: Vec<IslandDrop>,
  count: usize,
}

impl NavigationIslands {
  /// Island of a polygon not reached yet.
  const NONE: u32 = u32::MAX;

  /// The largest island.
  pub(crate) const MAIN: u32 = 0;

  /// Finds the islands of `mesh`, all else of which is built.
  pub(crate) fn find(mesh: &NavigationMesh) -> Self {
    let mut of_polygons: Vec<u32> = vec![Self::NONE; mesh.get_polygon_count()];
    let mut areas: Vec<f32> = Vec::new();

    for id in mesh.get_polygon_ids() {
      if of_polygons[id.get_index()] == Self::NONE {
        areas.push(Self::fill(mesh, id, areas.len() as u32, &mut of_polygons));
      }
    }

    let mut order: Vec<usize> = (0..areas.len()).collect();
    let mut places: Vec<u32> = vec![0; areas.len()];

    order.sort_by(|a, b| areas[*b].total_cmp(&areas[*a]));

    for (place, island) in (0..).zip(order) {
      places[island] = place;
    }

    for island in &mut of_polygons {
      *island = places[*island as usize];
    }

    Self {
      drops: Self::find_drops(mesh, &of_polygons),
      of_polygons,
      count: areas.len(),
    }
  }

  /// Returns the number of islands.
  pub(crate) fn get_count(&self) -> usize {
    self.count
  }

  /// Returns the island of polygon `id`.
  pub(crate) fn get_island(&self, id: NavigationPolygonId) -> u32 {
    self.of_polygons[id.get_index()]
  }

  /// Returns the size of the lists in bytes.
  pub(crate) fn get_size(&self) -> usize {
    size_of_val(self.of_polygons.as_slice()) + size_of_val(self.drops.as_slice())
  }

  /// Returns whether island `from` is island `to` or leads down to it, over others too.
  pub(crate) fn is_reachable(&self, from: u32, to: u32) -> bool {
    let mut seen: HashSet<u32> = HashSet::default();
    let mut open: Vec<u32> = vec![from];

    while let Some(island) = open.pop() {
      if island == to {
        return true;
      }

      if seen.insert(island) {
        let first: usize = self.drops.partition_point(|drop| drop.from < island);

        open.extend(
          self.drops[first..]
            .iter()
            .take_while(|drop| drop.from == island)
            .map(|drop| drop.to),
        );
      }
    }

    false
  }

  /// Marks the island of polygon `first` as `island`, and returns its area in square metres.
  fn fill(mesh: &NavigationMesh, first: NavigationPolygonId, island: u32, of_polygons: &mut [u32]) -> f32 {
    let mut open: Vec<NavigationPolygonId> = vec![first];
    let mut area: f32 = 0.0;

    of_polygons[first.get_index()] = island;

    while let Some(id) = open.pop() {
      let polygon: NavigationPolygon<'_> = mesh.get_polygon(id);

      area += polygon.get_area();

      for portal in polygon.get_portals() {
        let to: &mut u32 = &mut of_polygons[portal.polygon.get_index()];

        if *to == Self::NONE {
          *to = island;
          open.push(portal.polygon);
        }
      }
    }

    area
  }

  /// Finds the drops of `mesh` that lead to another island.
  fn find_drops(mesh: &NavigationMesh, of_polygons: &[u32]) -> Vec<IslandDrop> {
    let mut drops: Vec<IslandDrop> = mesh
      .get_polygon_ids()
      .flat_map(|id| mesh.get_polygon(id).get_links().iter().map(move |link| (id, link)))
      .filter(|(_, link)| link.kind == NavigationLinkKind::Drop)
      .map(|(id, link)| IslandDrop {
        from: of_polygons[id.get_index()],
        to: of_polygons[link.polygon.get_index()],
      })
      .filter(|drop| drop.from != drop.to)
      .collect();

    drops.sort_unstable();
    drops.dedup();
    drops
  }
}

use std::ops::Range;

use xrf_math::glam::{Vec2, Vec3};

use crate::cluster::cluster_builder::ClusterBuilder;
use crate::cluster::navigation_clusters::NavigationClusters;
use crate::mesh::navigation_islands::NavigationIslands;
use crate::mesh::navigation_link::NavigationLink;
use crate::mesh::navigation_polygon::NavigationPolygon;
use crate::mesh::navigation_polygon_id::NavigationPolygonId;
use crate::mesh::navigation_portal::NavigationPortal;
use crate::mesh::polygon_bounds::PolygonBounds;
use crate::mesh::polygon_starts::PolygonStarts;
use crate::mesh::portal_corners::PortalCorners;

/// Ground of a level creatures walk on: convex polygons, the portals between them and the links no step crosses.
///
/// Polygons are grouped in square tiles, row by row. [`crate::NavigationMeshBuilder`] builds one.
#[derive(Clone, Debug, PartialEq)]
pub struct NavigationMesh {
  /// Least x and z of the first tile.
  pub(crate) corner: Vec2,
  /// Length of a tile's side in metres.
  pub(crate) tile_size: f32,
  pub(crate) tile_columns: u32,
  /// First polygon of each tile, and the number of polygons last.
  pub(crate) tile_starts: Vec<u32>,
  /// Starts of each polygon, and the ends of the lists last.
  pub(crate) polygon_starts: Vec<PolygonStarts>,
  pub(crate) vertices: Vec<Vec3>,
  pub(crate) corners: Vec<u32>,
  pub(crate) portals: Vec<NavigationPortal>,
  pub(crate) links: Vec<NavigationLink>,
  pub(crate) height_vertices: Vec<Vec3>,
  pub(crate) height_triangles: Vec<[u8; 3]>,
  /// Box round each polygon, found from its corners and never saved.
  pub(crate) bounds: Vec<PolygonBounds>,
  /// This and those below are found from the rest by [`Self::with_derived`], and never saved.
  pub(crate) islands: NavigationIslands,
  pub(crate) clusters: NavigationClusters,
  pub(crate) portal_corners: PortalCorners,
}

impl NavigationMesh {
  /// Returns the number of polygons.
  pub fn get_polygon_count(&self) -> usize {
    self.polygon_starts.len() - 1
  }

  /// Returns the number of links.
  pub fn get_link_count(&self) -> usize {
    self.links.len()
  }

  /// Returns the number of islands, the parts no portal joins.
  pub fn get_island_count(&self) -> usize {
    self.islands.get_count()
  }

  /// Returns the id of every polygon.
  pub fn get_polygon_ids(&self) -> impl ExactSizeIterator<Item = NavigationPolygonId> + use<> {
    (0..self.get_polygon_count() as u32).map(NavigationPolygonId::of_index)
  }

  /// Returns a polygon.
  ///
  /// # Panics
  ///
  /// Panics when `id` is of another mesh and past the last polygon of this one.
  pub fn get_polygon(&self, id: NavigationPolygonId) -> NavigationPolygon<'_> {
    let starts: PolygonStarts = self.polygon_starts[id.get_index()];
    let ends: PolygonStarts = self.polygon_starts[id.get_index() + 1];

    NavigationPolygon {
      vertices: &self.vertices,
      corners: &self.corners[starts.corner as usize..ends.corner as usize],
      portals: &self.portals[starts.portal as usize..ends.portal as usize],
      links: &self.links[starts.link as usize..ends.link as usize],
      height_vertices: &self.height_vertices[starts.height_vertex as usize..ends.height_vertex as usize],
      height_triangles: &self.height_triangles[starts.height_triangle as usize..ends.height_triangle as usize],
    }
  }

  /// Returns a vertex a portal ends at.
  ///
  /// # Panics
  ///
  /// Panics when `vertex` is not of this mesh.
  pub fn get_vertex(&self, vertex: u32) -> Vec3 {
    self.vertices[vertex as usize]
  }

  /// Returns the left and the right end of a portal as a creature walks through it, each an x and z.
  pub(crate) fn get_portal_ends(&self, portal: &NavigationPortal) -> [Vec2; 2] {
    [portal.left, portal.right].map(|vertex| {
      let vertex: Vec3 = self.get_vertex(vertex);

      Vec2::new(vertex.x, vertex.z)
    })
  }

  /// Returns whether `place`, an x and z, lies on `portal`.
  pub(crate) fn is_on_portal(&self, portal: &NavigationPortal, place: Vec2) -> bool {
    self.measure_to_portal(portal, place) <= Self::EDGE_MARGIN
  }

  /// Returns the metres from `place`, an x and z, to `portal`.
  pub(crate) fn measure_to_portal(&self, portal: &NavigationPortal, place: Vec2) -> f32 {
    let [left, right]: [Vec2; 2] = self.get_portal_ends(portal);
    let edge: Vec2 = left - right;
    let along: f32 = ((place - right).dot(edge) / edge.length_squared()).clamp(0.0, 1.0);

    place.distance(right + edge * along)
  }

  /// Returns the size of the mesh in bytes.
  pub fn get_size(&self) -> usize {
    size_of_val(self.tile_starts.as_slice())
      + size_of_val(self.polygon_starts.as_slice())
      + size_of_val(self.vertices.as_slice())
      + size_of_val(self.corners.as_slice())
      + size_of_val(self.portals.as_slice())
      + size_of_val(self.links.as_slice())
      + size_of_val(self.height_vertices.as_slice())
      + size_of_val(self.height_triangles.as_slice())
      + self.islands.get_size()
      + self.clusters.get_size()
      + self.portal_corners.get_size()
      + size_of_val(self.bounds.as_slice())
  }

  /// Returns whether a creature gets on foot from polygon `from` to polygon `to`: through portals and down drops, never
  /// across a connection.
  ///
  /// # Panics
  ///
  /// Panics when a polygon is of another mesh and past the last one of this.
  pub fn is_reachable(&self, from: NavigationPolygonId, to: NavigationPolygonId) -> bool {
    self
      .islands
      .is_reachable(self.islands.get_island(from), self.islands.get_island(to))
  }

  /// Returns whether a creature gets on foot to polygon `id` from the main island, the largest from above.
  ///
  /// # Panics
  ///
  /// Panics when `id` is of another mesh and past the last polygon of this one.
  pub fn is_reachable_from_main_island(&self, id: NavigationPolygonId) -> bool {
    self
      .islands
      .is_reachable(NavigationIslands::MAIN, self.islands.get_island(id))
  }

  /// Finds what lookups and searches need of a mesh whose saved lists are complete.
  pub(crate) fn with_derived(mut self) -> Self {
    self.islands = NavigationIslands::find(&self);
    self.clusters = ClusterBuilder::new(&self).build();
    self.portal_corners = PortalCorners::find(&self);
    self
  }

  /// Finds the polygon nearest to `point`: from above first, then in height.
  ///
  /// `reach` is the most metres it may lie aside, and `reach_height` over or under. Unity calls it sampling a position,
  /// Detour finding the nearest polygon.
  pub fn find_nearest_polygon(&self, point: Vec3, reach: f32, reach_height: f32) -> Option<NavigationPolygonId> {
    let place: Vec2 = Vec2::new(point.x, point.z);

    self
      .find_polygons(place - Vec2::splat(reach), place + Vec2::splat(reach))
      .filter_map(|id| {
        let polygon: NavigationPolygon<'_> = self.get_polygon(id);
        let distance: f32 = polygon.get_distance(place);

        if distance > reach {
          return None;
        }

        let off: f32 = (polygon.get_height(place) - point.y).abs();

        (off <= reach_height).then_some((distance, off, id))
      })
      .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)))
      .map(|(_, _, id)| id)
  }

  /// Returns the polygons whose own box touches one from `minimum` to `maximum`, each an x and z.
  pub fn find_polygons(&self, minimum: Vec2, maximum: Vec2) -> impl Iterator<Item = NavigationPolygonId> + '_ {
    let columns: usize = self.tile_columns as usize;
    let rows: usize = (self.tile_starts.len() - 1).checked_div(columns).unwrap_or(0);
    let first: Vec2 = ((minimum - self.corner) / self.tile_size).floor();
    let last: Vec2 = ((maximum - self.corner) / self.tile_size).floor();

    Self::get_places(first.y, last.y, rows)
      .flat_map(move |row| Self::get_places(first.x, last.x, columns).map(move |column| row * columns + column))
      .flat_map(|tile| self.tile_starts[tile]..self.tile_starts[tile + 1])
      .filter(move |polygon| self.bounds[*polygon as usize].is_touching(minimum, maximum))
      .map(NavigationPolygonId::of_index)
  }

  /// Returns the tiles from `first` to `last` along a side of `count`.
  fn get_places(first: f32, last: f32, count: usize) -> Range<usize> {
    // A negative number and one that is not finite convert to 0 or the most, so neither leads past the side.
    first as usize..count.min((last + 1.0) as usize)
  }
}

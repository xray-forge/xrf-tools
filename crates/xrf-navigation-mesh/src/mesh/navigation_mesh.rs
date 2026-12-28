use std::ops::Range;

use xrf_math::glam::{Vec2, Vec3};

use crate::mesh::navigation_link::NavigationLink;
use crate::mesh::navigation_polygon::NavigationPolygon;
use crate::mesh::navigation_polygon_id::NavigationPolygonId;
use crate::mesh::navigation_portal::NavigationPortal;
use crate::mesh::polygon_starts::PolygonStarts;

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
}

impl NavigationMesh {
  /// Returns the number of polygons.
  pub fn get_polygon_count(&self) -> usize {
    self.polygon_starts.len() - 1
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
  }

  /// Finds the polygon of the tile under `point` nearest to it from above, then in height.
  ///
  /// `reach` is the most metres it may lie aside, and `reach_height` over or under.
  pub(crate) fn find_in_tile(&self, point: Vec3, reach: f32, reach_height: f32) -> Option<NavigationPolygonId> {
    let place: Vec2 = Vec2::new(point.x, point.z);

    self
      .get_tile(place)
      .map(NavigationPolygonId::of_index)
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

  /// Returns the polygons of the tile at `place`, an x and z. A place off the mesh has none.
  fn get_tile(&self, place: Vec2) -> Range<u32> {
    let tile: Vec2 = ((place - self.corner) / self.tile_size).floor();

    if tile.x < 0.0 || tile.y < 0.0 || tile.x >= self.tile_columns as f32 {
      return 0..0;
    }

    let index: usize = tile.y as usize * self.tile_columns as usize + tile.x as usize;

    match (self.tile_starts.get(index), self.tile_starts.get(index + 1)) {
      (Some(first), Some(end)) => *first..*end,
      _ => 0..0,
    }
  }
}

use xrf_math::glam::{Vec2, Vec3};

use crate::mesh::navigation_link::NavigationLink;
use crate::mesh::navigation_portal::NavigationPortal;

/// Convex piece of ground in a [`crate::NavigationMesh`].
#[derive(Clone, Copy, Debug)]
pub struct NavigationPolygon<'a> {
  pub(crate) vertices: &'a [Vec3],
  pub(crate) corners: &'a [u32],
  pub(crate) portals: &'a [NavigationPortal],
  pub(crate) links: &'a [NavigationLink],
  pub(crate) height_vertices: &'a [Vec3],
  pub(crate) height_triangles: &'a [[u8; 3]],
}

impl<'a> NavigationPolygon<'a> {
  /// Twice the area in square metres under which a height triangle is a line.
  const THIN_TRIANGLE: f32 = 1e-6;

  /// Metres off an edge, and share of its length, that count as none.
  const EDGE_SLACK: f32 = 1e-3;

  /// Returns the corners, counter-clockwise with x to the right and z up.
  pub fn get_corners(self) -> impl ExactSizeIterator<Item = Vec3> + Clone + 'a {
    self.corners.iter().map(move |corner| self.vertices[*corner as usize])
  }

  /// Returns the openings to neighbours.
  pub fn get_portals(self) -> &'a [NavigationPortal] {
    self.portals
  }

  /// Returns the links that start here.
  pub fn get_links(self) -> &'a [NavigationLink] {
    self.links
  }

  /// Returns the triangles that follow the ground's height.
  pub fn get_height_triangles(self) -> impl ExactSizeIterator<Item = [Vec3; 3]> + Clone + 'a {
    let vertices: &'a [Vec3] = self.height_vertices;

    self
      .height_triangles
      .iter()
      .map(move |triangle| triangle.map(|vertex| vertices[usize::from(vertex)]))
  }

  /// Returns the area seen from above, in square metres.
  pub fn get_area(self) -> f32 {
    let ends = self.get_corners().cycle().skip(1);

    self
      .get_corners()
      .zip(ends)
      .map(|(a, b)| (a.x * b.z - b.x * a.z) / 2.0)
      .sum()
  }

  /// Finds the parts of the edges that no opening covers, each from its start on, as Detour's `getPolyWallSegments`.
  pub fn find_walls(self) -> Vec<[Vec3; 2]> {
    let mut walls: Vec<[Vec3; 2]> = Vec::new();

    for (start, end) in self.get_corners().zip(self.get_corners().cycle().skip(1)) {
      let mut openings: Vec<[f32; 2]> = self
        .portals
        .iter()
        .filter_map(|portal| self.find_opening(portal, [start, end]))
        .collect();
      let mut from: f32 = 0.0;

      openings.sort_by(|a, b| a[0].total_cmp(&b[0]));

      for [first, last] in openings.into_iter().chain([[1.0, 1.0]]) {
        if first - from > Self::EDGE_SLACK {
          walls.push([start.lerp(end, from), start.lerp(end, first)]);
        }

        from = from.max(last);
      }
    }

    walls
  }

  /// Returns the shares of the edge from `start` to `end` between which `portal` opens it, or `None` for a portal of
  /// another edge.
  fn find_opening(self, portal: &NavigationPortal, [start, end]: [Vec3; 2]) -> Option<[f32; 2]> {
    let start: Vec2 = Vec2::new(start.x, start.z);
    let edge: Vec2 = Vec2::new(end.x, end.z) - start;
    // Leaving a polygon that runs counter-clockwise, the right end is nearer the edge's start.
    let offsets: [Vec2; 2] = [portal.right, portal.left].map(|vertex| {
      let vertex: Vec3 = self.vertices[vertex as usize];

      Vec2::new(vertex.x, vertex.z) - start
    });

    offsets
      .iter()
      .all(|offset| (offset.perp_dot(edge) / edge.length()).abs() < Self::EDGE_SLACK)
      .then(|| offsets.map(|offset| (offset.dot(edge) / edge.length_squared()).clamp(0.0, 1.0)))
  }

  /// Returns the distance in metres from `point`, an x and z, to the polygon seen from above, 0 inside it.
  pub fn get_distance(self, point: Vec2) -> f32 {
    let mut is_inside: bool = true;
    let mut nearest: f32 = f32::INFINITY;

    for (start, end) in self.get_corners().zip(self.get_corners().cycle().skip(1)) {
      let start: Vec2 = Vec2::new(start.x, start.z);
      let edge: Vec2 = Vec2::new(end.x, end.z) - start;
      let offset: Vec2 = point - start;
      let along: f32 = (offset.dot(edge) / edge.length_squared().max(f32::MIN_POSITIVE)).clamp(0.0, 1.0);

      is_inside &= edge.perp_dot(offset) >= 0.0;
      nearest = nearest.min(offset.distance(edge * along));
    }

    if is_inside { 0.0 } else { nearest }
  }

  /// Returns the height of the ground at `point`, an x and z inside the polygon.
  pub fn get_height(self, point: Vec2) -> f32 {
    let mut deepest: f32 = f32::NEG_INFINITY;
    let mut height: f32 = self.get_corners().next().map_or(0.0, |corner| corner.y);

    for [a, b, c] in self.get_height_triangles() {
      let origin: Vec2 = Vec2::new(a.x, a.z);
      let first: Vec2 = Vec2::new(b.x, b.z) - origin;
      let second: Vec2 = Vec2::new(c.x, c.z) - origin;
      let offset: Vec2 = point - origin;
      let area: f32 = first.perp_dot(second);

      if area.abs() < Self::THIN_TRIANGLE {
        continue;
      }

      let along_first: f32 = offset.perp_dot(second) / area;
      let along_second: f32 = first.perp_dot(offset) / area;
      // A point on an edge takes the triangle it lies deepest in, so rounding never leaves it without a height.
      let depth: f32 = along_first.min(along_second).min(1.0 - along_first - along_second);

      if depth > deepest {
        deepest = depth;
        height = a.y + along_first * (b.y - a.y) + along_second * (c.y - a.y);
      }
    }

    height
  }
}

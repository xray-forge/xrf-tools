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

  /// Returns the edges seen from above, each from its start to its end.
  fn get_edges(self) -> impl Iterator<Item = [Vec2; 2]> + 'a {
    let corners: &'a [u32] = self.corners;
    let flatten = move |corner: u32| {
      let corner: Vec3 = self.vertices[corner as usize];

      Vec2::new(corner.x, corner.z)
    };
    let mut start: Vec2 = corners.last().map_or(Vec2::ZERO, |corner| flatten(*corner));

    corners.iter().map(move |corner| {
      let end: Vec2 = flatten(*corner);

      [std::mem::replace(&mut start, end), end]
    })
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

    for (first, last) in self.corners.iter().zip(self.corners.iter().cycle().skip(1)) {
      // Mostly one opening takes the whole edge.
      if self
        .portals
        .iter()
        .any(|portal| (portal.right, portal.left) == (*first, *last))
      {
        continue;
      }

      let [start, end]: [Vec3; 2] = [first, last].map(|corner| self.vertices[*corner as usize]);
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
    self.find_nearest_point(point).distance(point)
  }

  /// Returns whether `point`, an x and z, is inside the polygon seen from above, or on its edge.
  pub fn is_inside(self, point: Vec2) -> bool {
    self
      .get_edges()
      .all(|[start, end]| (end - start).perp_dot(point - start) >= 0.0)
  }

  /// Finds the place of the polygon, seen from above, nearest to `point`, an x and z: the point itself inside it.
  pub fn find_nearest_point(self, point: Vec2) -> Vec2 {
    if self.is_inside(point) {
      return point;
    }

    let mut nearest: Vec2 = point;
    let mut least: f32 = f32::INFINITY;

    for [start, end] in self.get_edges() {
      let edge: Vec2 = end - start;
      let offset: Vec2 = point - start;
      let along: f32 = (offset.dot(edge) / edge.length_squared().max(f32::MIN_POSITIVE)).clamp(0.0, 1.0);

      let distance: f32 = offset.distance_squared(edge * along);

      if distance < least {
        least = distance;
        nearest = start + edge * along;
      }
    }

    nearest
  }

  /// Returns how many times `way` a line from `place` inside goes before it leaves the polygon, infinite for no way.
  pub(crate) fn find_exit(self, place: Vec2, way: Vec2) -> f32 {
    self
      .get_edges()
      .filter_map(|[start, end]| {
        let edge: Vec2 = end - start;
        let turn: f32 = edge.perp_dot(way);

        (turn < 0.0).then(|| edge.perp_dot(start - place) / turn)
      })
      .fold(f32::INFINITY, f32::min)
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

      if depth > 0.0 {
        break;
      }
    }

    height
  }
}

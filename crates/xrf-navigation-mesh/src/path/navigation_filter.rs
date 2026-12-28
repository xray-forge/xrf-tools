use xrf_math::glam::{Vec2, Vec3};

use crate::lookup::straight_walk::StraightWalk;
use crate::mesh::navigation_location::NavigationLocation;
use crate::mesh::navigation_mesh::NavigationMesh;
use crate::mesh::navigation_polygon::NavigationPolygon;
use crate::path::navigation_obstacle::NavigationObstacle;
use crate::path::navigation_obstacles::NavigationObstacles;
use crate::path::polygon_crossing::PolygonCrossing;

/// Costs of crossing a mesh for one creature (Detour `dtQueryFilter`, Unreal `FNavigationQueryFilter`).
///
/// No ground is closed to anybody: a creature only goes some way round what is narrow or blocked.
#[derive(Clone, Copy, Debug)]
pub struct NavigationFilter<'a> {
  /// Radius in metres of the creature's body.
  pub radius: f32,
  /// Bodies in its way.
  pub obstacles: &'a NavigationObstacles,
}

impl NavigationFilter<'_> {
  /// Metres a creature goes round rather than push past a body with no room beside it.
  const BLOCKED_COST: f32 = 7.0;

  /// Metres a creature goes round rather than squeeze through an opening narrower than its body, or past a corner
  /// nearer than its side.
  const NARROW_COST: f32 = 1.4;

  /// Returns the metres a straight walk over `mesh` from `from` to `to` counts for beyond its length, or `None` when it
  /// does not get there (Detour `DT_RAYCAST_USE_COSTS`).
  ///
  /// A walk that costs nothing is as good as any path. One that brushes a corner is not: a path turns further from it.
  ///
  /// # Panics
  ///
  /// Panics when `from` is of another mesh and past the last polygon of this one.
  pub fn measure_walk(self, mesh: &NavigationMesh, from: NavigationLocation, to: Vec3) -> Option<f32> {
    let mut walk: StraightWalk<'_> = StraightWalk::new(mesh, from, to);

    walk.run().is_at(to).then(|| {
      walk
        .list_crossings()
        .into_iter()
        .map(|crossing| {
          let brushed: f32 = match crossing.portals[1] {
            Some(portal) if self.is_brushing_corner(mesh, portal, crossing.to) => Self::NARROW_COST,
            _ => 0.0,
          };

          self.get_crossing_cost(mesh, crossing) + brushed
        })
        .sum()
    })
  }

  /// Returns the extra cost in metres of the opening of portal `index` of `mesh`.
  pub(crate) fn get_opening_cost(self, mesh: &NavigationMesh, index: u32) -> f32 {
    let [left, right]: [Vec2; 2] = mesh.get_portal_ends(&mesh.portals[index as usize]);

    if mesh.portal_corners.get(index) == [true, true] && self.is_too_narrow(left.distance(right)) {
      Self::NARROW_COST
    } else {
      0.0
    }
  }

  /// Returns whether a creature that crosses portal `index` of `mesh` at `place` has the corner of a wall nearer than
  /// its side.
  fn is_brushing_corner(self, mesh: &NavigationMesh, index: u32, place: Vec2) -> bool {
    mesh
      .get_portal_ends(&mesh.portals[index as usize])
      .into_iter()
      .zip(mesh.portal_corners.get(index))
      .any(|(end, is_corner)| is_corner && end.distance(place) < self.radius - NavigationMesh::EDGE_MARGIN)
  }

  /// Returns the extra cost in metres of the bodies in the way of `crossing` over `mesh`.
  ///
  /// A body counts once, and only where it leaves no room to pass on either side: in open ground a creature steps
  /// round it.
  pub(crate) fn get_crossing_cost(self, mesh: &NavigationMesh, crossing: PolygonCrossing) -> f32 {
    let is_in_way = |obstacle: &&NavigationObstacle| -> bool {
      self.is_blocking_ground(mesh, crossing, obstacle)
        || crossing
          .portals
          .into_iter()
          .flatten()
          .any(|portal| self.is_blocking_opening(mesh, portal, obstacle))
    };

    Self::BLOCKED_COST * self.obstacles.get_on(crossing.polygon).iter().filter(is_in_way).count() as f32
  }

  /// Returns whether `obstacle` stands beside the way of `crossing`, with no room to a wall of the polygon on either
  /// side.
  fn is_blocking_ground(self, mesh: &NavigationMesh, crossing: PolygonCrossing, obstacle: &NavigationObstacle) -> bool {
    let way: Vec2 = crossing.to - crossing.from;
    let place: Vec2 = obstacle.get_place();
    let along: f32 = (place - crossing.from).dot(way);

    along > 0.0
      && along < way.length_squared()
      && [way.perp(), -way.perp()].into_iter().all(|side| {
        self.is_too_narrow(Self::measure_room(mesh, mesh.get_polygon(crossing.polygon), place, side) - obstacle.radius)
      })
  }

  /// Returns whether `obstacle` meets a creature in the opening of portal `index` and leaves it no room to a wall at
  /// either end.
  ///
  /// The ground on both sides of a thin wall is wide, so there a doorway is told by its opening alone.
  fn is_blocking_opening(self, mesh: &NavigationMesh, index: u32, obstacle: &NavigationObstacle) -> bool {
    let [left, right]: [Vec2; 2] = mesh.get_portal_ends(&mesh.portals[index as usize]);
    let [is_left_corner, is_right_corner]: [bool; 2] = mesh.portal_corners.get(index);
    let width: f32 = left.distance(right);
    let edge: Vec2 = (left - right) / width;
    let offset: Vec2 = obstacle.get_place() - right;
    let along: f32 = edge.dot(offset);

    is_left_corner
      && is_right_corner
      && edge.perp_dot(offset).abs() < obstacle.radius + self.radius
      && self.is_too_narrow(along - obstacle.radius)
      && self.is_too_narrow(width - along - obstacle.radius)
  }

  /// Returns whether the creature's body is wider than `room` metres.
  fn is_too_narrow(self, room: f32) -> bool {
    room < 2.0 * self.radius
  }

  /// Returns the metres from `place` toward `side` to a wall of `polygon`, infinite where it opens.
  fn measure_room(mesh: &NavigationMesh, polygon: NavigationPolygon<'_>, place: Vec2, side: Vec2) -> f32 {
    let share: f32 = polygon.find_exit(place, side);
    let end: Vec2 = place + side * share;
    let is_open: bool = polygon
      .get_portals()
      .iter()
      .any(|portal| mesh.is_on_portal(portal, end));

    if is_open { f32::INFINITY } else { side.length() * share }
  }
}

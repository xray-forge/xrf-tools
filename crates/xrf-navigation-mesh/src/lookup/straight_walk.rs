use xrf_math::glam::{Vec2, Vec3};

use crate::mesh::navigation_location::NavigationLocation;
use crate::mesh::navigation_mesh::NavigationMesh;
use crate::mesh::navigation_polygon::NavigationPolygon;
use crate::mesh::navigation_polygon_id::NavigationPolygonId;
use crate::mesh::navigation_portal::NavigationPortal;
use crate::mesh::navigation_raycast::NavigationRaycast;

/// Straight walks over the ground.
impl NavigationMesh {
  /// Walks straight from `from` toward `to` in the level's plane, through portals alone (Detour
  /// `dtNavMeshQuery::raycast`).
  ///
  /// A walk may touch the corner of a wall. No drop is taken: it ends at the ledge.
  ///
  /// # Panics
  ///
  /// Panics when `from` is of another mesh and past the last polygon of this one.
  pub fn raycast(&self, from: NavigationLocation, to: Vec3) -> NavigationRaycast {
    StraightWalk::new(self, from, to).run(None)
  }

  /// Returns whether a straight walk from `from` gets to `to` on its floor.
  ///
  /// # Panics
  ///
  /// Panics when `from` is of another mesh and past the last polygon of this one.
  pub fn is_way_clear(&self, from: NavigationLocation, to: NavigationLocation) -> bool {
    !StraightWalk::new(self, from, to.position)
      .run(Some(to.polygon))
      .is_blocked
  }
}

/// Walk in a straight line from polygon to polygon.
struct StraightWalk<'a> {
  mesh: &'a NavigationMesh,
  start: Vec2,
  travel: Vec2,
  /// Polygons still to walk into, the best last. More than one lie ahead only where the line touches a corner.
  open: Vec<Crossing>,
  /// Last place reached so far.
  farthest: Crossing,
  seen: Vec<NavigationPolygonId>,
}

impl<'a> StraightWalk<'a> {
  /// Metres beside an opening's end at which a line still passes it.
  const SLACK: f32 = 1e-3;

  fn new(mesh: &'a NavigationMesh, from: NavigationLocation, to: Vec3) -> Self {
    let start: Vec2 = Vec2::new(from.position.x, from.position.z);
    let first: Crossing = Crossing {
      polygon: from.polygon,
      share: 0.0,
      room: 0.0,
    };

    Self {
      mesh,
      start,
      travel: Vec2::new(to.x, to.z) - start,
      open: vec![first],
      farthest: first,
      seen: Vec::new(),
    }
  }

  /// Walks to the end of the line, on polygon `goal` when given, or as far as it gets.
  fn run(mut self, goal: Option<NavigationPolygonId>) -> NavigationRaycast {
    let end: Vec2 = self.start + self.travel;

    while let Some(crossing) = self.open.pop() {
      if self.seen.contains(&crossing.polygon) {
        continue;
      }

      let polygon: NavigationPolygon<'_> = self.mesh.get_polygon(crossing.polygon);

      self.seen.push(crossing.polygon);

      if polygon.get_distance(end) <= NavigationMesh::EDGE_MARGIN {
        if goal.is_none_or(|goal| goal == crossing.polygon) {
          return NavigationRaycast {
            location: self.mesh.locate_on(crossing.polygon, end),
            is_blocked: false,
          };
        }

        self.open_round(polygon, end);
      }

      let share: f32 = polygon.find_exit(self.start, self.travel).max(crossing.share);

      if share > self.farthest.share {
        self.farthest = Crossing { share, ..crossing };
      }

      self.cross(polygon);
    }

    NavigationRaycast {
      location: self.mesh.locate_on(
        self.farthest.polygon,
        self.start + self.travel * self.farthest.share.min(1.0),
      ),
      is_blocked: true,
    }
  }

  /// Opens the polygons past the portals of `polygon` that the line leaves through, the one with the most room last.
  fn cross(&mut self, polygon: NavigationPolygon<'_>) {
    let first: usize = self.open.len();

    for portal in polygon.get_portals() {
      self.open.extend(self.pass(portal));
    }

    self.open[first..].sort_by(|a, b| a.room.total_cmp(&b.room));
  }

  /// Opens the polygons past the portals of `polygon` that `end`, where the line ends, lies on.
  fn open_round(&mut self, polygon: NavigationPolygon<'_>, end: Vec2) {
    let round = polygon
      .get_portals()
      .iter()
      .filter(|portal| self.mesh.is_on_portal(portal, end))
      .map(|portal| Crossing {
        polygon: portal.polygon,
        share: 1.0,
        room: 0.0,
      });

    self.open.extend(round);
  }

  /// Returns where the line leaves through `portal` or begins to run along it, or `None` when it passes beside it or
  /// ends before.
  fn pass(&self, portal: &NavigationPortal) -> Option<Crossing> {
    let [left, right]: [Vec2; 2] = self.mesh.get_portal_ends(portal).map(|end| end - self.start);
    let edge: Vec2 = left - right;
    let turn: f32 = edge.perp_dot(self.travel);
    let length: f32 = self.travel.length();

    // How far each end lies to the left of the line.
    let sides: [f32; 2] = [left, right].map(|end| self.travel.perp_dot(end) / length);
    let is_along: bool = sides.iter().all(|side| side.abs() <= Self::SLACK);

    // A line that enters through the portal does not leave by it.
    if turn >= 0.0 && !is_along {
      return None;
    }

    let room: f32 = sides[0].min(-sides[1]);
    // A line that hardly leaves through an edge meets it anywhere, so the meeting is kept between the ends.
    let shares: [f32; 2] = [left, right].map(|end| end.dot(self.travel) / (length * length));
    let (first, last): (f32, f32) = (shares[0].min(shares[1]), shares[0].max(shares[1]));
    let share: f32 = if is_along {
      first.max(0.0)
    } else {
      (edge.perp_dot(right) / turn).clamp(first, last)
    };

    (room >= -Self::SLACK && share * length <= length + Self::SLACK).then_some(Crossing {
      polygon: portal.polygon,
      share,
      room,
    })
  }
}

/// Polygon a line walks into.
#[derive(Clone, Copy, Debug)]
struct Crossing {
  polygon: NavigationPolygonId,
  /// Share of the way at which it does.
  share: f32,
  /// Metres to the nearer end of the opening.
  room: f32,
}

use xrf_math::glam::{Vec2, Vec3};

use crate::mesh::navigation_location::NavigationLocation;
use crate::mesh::navigation_mesh::NavigationMesh;
use crate::mesh::navigation_polygon::NavigationPolygon;
use crate::mesh::navigation_polygon_id::NavigationPolygonId;
use crate::mesh::navigation_portal::NavigationPortal;
use crate::mesh::navigation_raycast::NavigationRaycast;
use crate::path::polygon_crossing::PolygonCrossing;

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
    StraightWalk::new(self, from, to).run()
  }

  /// Returns whether a straight walk from `from` gets to `to`, on its floor.
  ///
  /// # Panics
  ///
  /// Panics when `from` is of another mesh and past the last polygon of this one.
  pub fn is_way_clear(&self, from: NavigationLocation, to: Vec3) -> bool {
    self.raycast(from, to).is_at(to)
  }
}

/// Walk in a straight line from polygon to polygon.
pub(crate) struct StraightWalk<'a> {
  mesh: &'a NavigationMesh,
  start: Vec2,
  travel: Vec2,
  /// Polygons still to walk into, the best last. More than one lie ahead only where the line touches a corner.
  open: Vec<Crossing>,
  /// Polygons walked into, in order.
  walked: Vec<Crossing>,
}

impl<'a> StraightWalk<'a> {
  /// Metres beside an opening's end at which a line still passes it.
  const SLACK: f32 = 1e-3;

  /// Creates the walk over `mesh` from `from` toward `to`.
  pub(crate) fn new(mesh: &'a NavigationMesh, from: NavigationLocation, to: Vec3) -> Self {
    let start: Vec2 = Vec2::new(from.position.x, from.position.z);

    Self {
      mesh,
      start,
      travel: Vec2::new(to.x, to.z) - start,
      open: vec![Crossing {
        polygon: from.polygon,
        share: 0.0,
        room: 0.0,
        entry: None,
      }],
      walked: Vec::new(),
    }
  }

  /// Walks to the end of the line or as far as it gets.
  pub(crate) fn run(&mut self) -> NavigationRaycast {
    let end: Vec2 = self.start + self.travel;
    let mut farthest: Option<Crossing> = None;

    while let Some(crossing) = self.open.pop() {
      if self.walked.iter().any(|walked| walked.polygon == crossing.polygon) {
        continue;
      }

      let polygon: NavigationPolygon<'_> = self.mesh.get_polygon(crossing.polygon);

      self.walked.push(crossing);

      if polygon.get_distance(end) <= NavigationMesh::EDGE_MARGIN {
        return NavigationRaycast {
          location: self.mesh.locate_on(crossing.polygon, end),
          is_blocked: false,
        };
      }

      let share: f32 = polygon.find_exit(self.start, self.travel).max(crossing.share);

      if farthest.is_none_or(|farthest| share > farthest.share) {
        farthest = Some(Crossing { share, ..crossing });
      }

      self.cross(crossing.polygon);
    }

    let Crossing { polygon, share, .. } = farthest.unwrap_or(self.walked[0]);

    NavigationRaycast {
      location: self.mesh.locate_on(polygon, self.start + self.travel * share.min(1.0)),
      is_blocked: true,
    }
  }

  /// Returns how the walk crossed each polygon on its way to the end it got to, the last first.
  pub(crate) fn list_crossings(&self) -> Vec<PolygonCrossing> {
    let mut crossings: Vec<PolygonCrossing> = Vec::new();
    let mut next: Option<&Crossing> = self.walked.last();
    let mut to: Vec2 = self.start + self.travel;
    let mut exit: Option<u32> = None;

    while let Some(crossing) = next {
      let from: Vec2 = self.start + self.travel * crossing.share;

      crossings.push(PolygonCrossing {
        polygon: crossing.polygon,
        from,
        to,
        portals: [crossing.entry.map(|entry| entry.portal), exit],
      });
      to = from;
      exit = crossing.entry.map(|entry| entry.portal);
      next = crossing.entry.map(|entry| &self.walked[entry.walked]);
    }

    crossings
  }

  /// Opens the polygons past the portals of the polygon last walked into, `id`, that the line leaves through, the one
  /// with the most room last.
  fn cross(&mut self, id: NavigationPolygonId) {
    let first: usize = self.open.len();
    let walked: usize = self.walked.len() - 1;
    let portals: u32 = self.mesh.polygon_starts[id.get_index()].portal;

    for (portal, index) in self.mesh.get_polygon(id).get_portals().iter().zip(portals..) {
      let crossing: Option<Crossing> = self.pass(portal).map(|crossing| Crossing {
        entry: Some(Entry { portal: index, walked }),
        ..crossing
      });

      self.open.extend(crossing);
    }

    self.open[first..].sort_by(|a, b| a.room.total_cmp(&b.room));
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
      entry: None,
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
  /// Opening it came by, `None` where the walk begins.
  entry: Option<Entry>,
}

/// Opening a line walks through.
#[derive(Clone, Copy, Debug)]
struct Entry {
  /// Place of the portal in the mesh's list.
  portal: u32,
  /// Place of the polygon before it among those walked into.
  walked: usize,
}

use xrf_math::glam::{Vec2, Vec3};

use crate::mesh::navigation_location::NavigationLocation;
use crate::mesh::navigation_mesh::NavigationMesh;
use crate::mesh::navigation_polygon_id::NavigationPolygonId;

/// Steps over the ground.
impl NavigationMesh {
  /// Steps from `from` toward `to` in the level's plane, sliding along the walls in the way (Detour
  /// `moveAlongSurface`).
  ///
  /// The step ends at the ground nearest to `to` that is reached without leaving the circle over the step. So a long
  /// one may go round a wall, and is a path's to find. No drop is taken.
  ///
  /// # Panics
  ///
  /// Panics when `from` is of another mesh and past the last polygon of this one.
  pub fn move_along(&self, from: NavigationLocation, to: Vec3) -> NavigationLocation {
    let [start, end]: [Vec2; 2] = [from.position, to].map(|place| Vec2::new(place.x, place.z));
    let middle: Vec2 = start.midpoint(end);
    let reach: f32 = start.distance(end) / 2.0 + Self::EDGE_MARGIN;
    let mut open: Vec<NavigationPolygonId> = vec![from.polygon];
    let mut next: usize = 0;
    let mut nearest: SurfacePlace = SurfacePlace {
      polygon: from.polygon,
      place: start,
      left: start.distance(end),
    };

    while let Some(id) = open.get(next).copied()
      && nearest.left > 0.0
    {
      let place: Vec2 = self.get_polygon(id).find_nearest_point(end);
      let left: f32 = place.distance(end);

      if left < nearest.left {
        nearest = SurfacePlace {
          polygon: id,
          place,
          left,
        };
      }

      for portal in self.get_polygon(id).get_portals() {
        if !open.contains(&portal.polygon) && self.measure_to_portal(portal, middle) <= reach {
          open.push(portal.polygon);
        }
      }

      next += 1;
    }

    self.locate_on(nearest.polygon, nearest.place)
  }
}

/// Place a step may end at.
struct SurfacePlace {
  polygon: NavigationPolygonId,
  /// An x and z.
  place: Vec2,
  /// Metres left from there to where the step is headed.
  left: f32,
}

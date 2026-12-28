use xrf_math::glam::{Vec2, Vec3};

use crate::mesh::navigation_link_kind::NavigationLinkKind;
use crate::mesh::navigation_location::NavigationLocation;
use crate::mesh::navigation_mesh::NavigationMesh;
use crate::mesh::navigation_polygon::NavigationPolygon;
use crate::mesh::navigation_polygon_id::NavigationPolygonId;

/// Lookups of the ground at a creature's feet.
impl NavigationMesh {
  /// Metres beside a polygon that still count as on it, more than rounding moves a point kilometres from the origin.
  pub(crate) const EDGE_MARGIN: f32 = 0.01;

  /// Returns the ground a creature with its feet at `position` stands on, or `None` off the mesh. Of stacked floors,
  /// the one nearest in height wins.
  ///
  /// Returns `None` too when the ground is further over the feet than a step climbs, or under them than a drop leads,
  /// as on a roof the mesh does not cover.
  pub fn find_standing(&self, position: Vec3) -> Option<NavigationLocation> {
    self
      .find_ground(position, Self::EDGE_MARGIN)
      .filter(|ground| Self::is_within_step(position, ground.position))
  }

  /// Returns the ground a creature put or landed with its feet at `position` walks on from, or `None` without one
  /// within `reach` metres aside, at a height as for [`Self::find_standing`].
  pub fn find_landing(&self, position: Vec3, reach: f32) -> Option<NavigationLocation> {
    self
      .find_ground(position, reach)
      .filter(|ground| Self::is_within_step(position, ground.position))
  }

  /// Returns the ground nearest to `point` in space (Detour `findNearestPoly`, Unreal `ProjectPointToNavigation`), or
  /// `None` without any within `reach` metres aside, a centimetre at least.
  ///
  /// Ground straight under or over the point is as near as it is further than a step in height, so a floor just beside
  /// the point wins over one a storey off.
  pub fn find_ground(&self, point: Vec3, reach: f32) -> Option<NavigationLocation> {
    // Mostly a floor lies within a step straight under the point, and none is nearer: the whole reach is looked over
    // last.
    let under: Option<Ground> = self.find_ground_within(point, Self::EDGE_MARGIN);

    if reach <= Self::EDGE_MARGIN || under.is_some_and(|ground| ground.distance == 0.0) {
      return under.map(|ground| ground.location);
    }

    self.find_ground_within(point, reach).map(|ground| ground.location)
  }

  /// Returns the place on polygon `id` nearest to `place`, an x and z.
  pub(crate) fn locate_on(&self, id: NavigationPolygonId, place: Vec2) -> NavigationLocation {
    let polygon: NavigationPolygon<'_> = self.get_polygon(id);

    Self::locate_at(id, polygon, polygon.find_nearest_point(place))
  }

  /// Returns the location at `place`, an x and z on polygon `id`.
  fn locate_at(id: NavigationPolygonId, polygon: NavigationPolygon<'_>, place: Vec2) -> NavigationLocation {
    NavigationLocation {
      position: Vec3::new(place.x, polygon.get_height(place), place.y),
      polygon: id,
    }
  }

  /// Returns the ground of polygon `id` nearest to `point`, or `None` when it is over `reach` metres aside.
  fn find_ground_on(&self, id: NavigationPolygonId, point: Vec3, reach: f32) -> Option<Ground> {
    let place: Vec2 = Vec2::new(point.x, point.z);
    let polygon: NavigationPolygon<'_> = self.get_polygon(id);
    let nearest: Vec2 = polygon.find_nearest_point(place);
    let aside: f32 = nearest.distance(place);

    (aside <= reach).then(|| {
      let location: NavigationLocation = Self::locate_at(id, polygon, nearest);
      let off: f32 = (location.position.y - point.y).abs();

      Ground {
        distance: if aside <= Self::EDGE_MARGIN {
          (off - NavigationLinkKind::MAX_STEP).max(0.0)
        } else {
          aside.hypot(off)
        },
        off,
        location,
      }
    })
  }

  /// Finds the ground nearest to `point` among all polygons within `reach` metres aside, at least the edge's margin.
  fn find_ground_within(&self, point: Vec3, reach: f32) -> Option<Ground> {
    let place: Vec2 = Vec2::new(point.x, point.z);
    let mut nearest: Option<Ground> = None;

    for id in self.find_polygons(place - Vec2::splat(reach), place + Vec2::splat(reach)) {
      let most: f32 = nearest.map_or(reach, |nearest| nearest.distance.clamp(Self::EDGE_MARGIN, reach));
      let Some(ground) = self.find_ground_on(id, point, most) else {
        continue;
      };

      if nearest.is_none_or(|nearest| (ground.distance, ground.off) < (nearest.distance, nearest.off)) {
        nearest = Some(ground);
      }
    }

    nearest
  }

  /// Returns whether a step or a drop leads over the height from feet at `position` to `ground`.
  fn is_within_step(position: Vec3, ground: Vec3) -> bool {
    (-NavigationLinkKind::MAX_DROP..=NavigationLinkKind::MAX_STEP).contains(&(ground.y - position.y))
  }
}

/// Ground found near a point.
#[derive(Clone, Copy)]
struct Ground {
  /// Metres from the point in space, or those beyond a step for ground straight under or over it.
  distance: f32,
  /// Metres of height from the point, which tell equals apart.
  off: f32,
  location: NavigationLocation,
}

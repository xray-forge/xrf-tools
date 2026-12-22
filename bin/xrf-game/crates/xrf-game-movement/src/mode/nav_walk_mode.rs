use xrf_game_objects::ObjectPlace;
use xrf_math::glam::Vec3;

use crate::floor::nav_floor::NavFloor;
use crate::floor::nav_floor_location::NavFloorLocation;

/// Walking on the level's AI map without the physics world, as every creature but the player does (Unreal
/// `MOVE_NavWalking`). It decides nothing: the velocity and heading come limited from the creature's controller.
#[derive(Clone, Copy, Debug)]
pub(crate) struct NavWalkMode;

impl NavWalkMode {
  /// Returns `place` moved by `offset` along the ground as far as `floor` leads, standing on it there. A creature moved
  /// nowhere, off the map or on a level without one stands where it is.
  pub(crate) fn walk(place: ObjectPlace, offset: Vec3, floor: Option<&dyn NavFloor>) -> ObjectPlace {
    let walked: Option<NavFloorLocation> = floor
      .filter(|_| offset != Vec3::ZERO)
      .and_then(|floor| floor.walk(place.position, place.level_vertex, place.position + offset));

    walked.map_or(place, |location| ObjectPlace {
      position: location.position,
      level_vertex: Some(location.level_vertex),
      ..place
    })
  }
}

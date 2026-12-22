use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_world::{Online, Store};
use xrf_math::glam::Vec3;

use crate::config::navigation_config::NavigationConfig;
use crate::crowd::crowd::Crowd;
use crate::goal::move_request::MoveRequest;
use crate::navigation::navigation_grid::NavigationGrid;
use crate::path::path_follower::PathFollower;

/// One creature's steering: the creature, the move and the focus picked for it among its sources, how it moves now, the
/// navigation configs, whose sections' settings limit it, the paths, whose row of the creature it writes, the object
/// registry, read for where it stands, the crowd, whom it goes round, and the level's navigation grid, `None` for a
/// level without one.
pub struct SteeringContext<'a> {
  pub id: ObjectId,
  /// `None` for a creature no source moves, whose path ends.
  pub request: Option<MoveRequest>,
  /// Engine-space point it turns to face; `None` to face its way.
  pub focus: Option<Vec3>,
  /// Engine-space velocity its body moved at last tick, in metres a second.
  pub velocity: Vec3,
  pub config: &'a NavigationConfig,
  pub paths: &'a mut Store<PathFollower, Online>,
  pub objects: &'a ObjectRegistry,
  pub crowd: &'a Crowd,
  pub navigation_grid: Option<&'a NavigationGrid>,
}

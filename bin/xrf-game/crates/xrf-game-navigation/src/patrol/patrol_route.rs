use std::sync::Arc;

use xrf_game_archive::Archived;

use crate::navigation::move_goal::MoveGoal;
use crate::patrol::patrol_route_type::PatrolRouteType;

/// An object's place on the patrol it follows: the point it walks to and the one it came from.
/// xray16: `CPatrolPathManager`.
#[derive(Clone, Debug, PartialEq, Archived)]
pub struct PatrolRoute {
  /// Name of the spawn patrol followed.
  pub patrol: Arc<str>,
  /// Index of the point walked to.
  pub point: u32,
  /// Index of the point last reached; `None` on the way to the first.
  pub previous: Option<u32>,
  pub route_type: PatrolRouteType,
  /// The point walked to, at the speed the walk started at.
  #[archived(required)]
  pub goal: MoveGoal,
}

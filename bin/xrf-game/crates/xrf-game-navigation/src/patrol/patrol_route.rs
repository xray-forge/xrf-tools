use std::sync::Arc;

use xrf_game_serialization::StateSerialize;

use crate::goal::move_goal::MoveGoal;
use crate::patrol::patrol_route_type::PatrolRouteType;

/// Place of a creature on the patrol it follows (`CPatrolPathManager`).
#[derive(Clone, Debug, PartialEq, StateSerialize)]
pub struct PatrolRoute {
  /// Name of the spawn patrol.
  pub patrol: Arc<str>,
  /// Index of the point walked to.
  pub point: u32,
  /// Index of the point last reached; `None` on the way to the first.
  pub previous: Option<u32>,
  pub route_type: PatrolRouteType,
  /// Goal at the point walked to, at the speed the walk started at.
  #[state(required)]
  pub goal: MoveGoal,
}

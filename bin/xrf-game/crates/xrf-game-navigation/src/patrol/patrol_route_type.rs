use serde::Serialize;
use xrf_game_definition::DefinitionChoice;
use xrf_game_serialization::StateSerialize;

/// Behaviour of a patrol follower at a dead end, a point whose only link leads back (`EPatrolRouteType`). A point
/// without links always ends the follow.
#[derive(Clone, Copy, Debug, Default, DefinitionChoice, Eq, PartialEq, Serialize, StateSerialize)]
#[serde(rename_all = "snake_case")]
pub enum PatrolRouteType {
  /// Ends the follow there.
  #[state(tag = 0)]
  Stop,
  /// Walks back the way it came.
  #[state(tag = 1)]
  #[default]
  Continue,
}

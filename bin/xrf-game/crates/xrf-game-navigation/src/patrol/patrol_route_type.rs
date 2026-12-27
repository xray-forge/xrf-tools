use serde::{Deserialize, Serialize};
use xrf_game_serialization::StateSerialize;

/// Behaviour of a patrol follower at a dead end, a point whose only link leads back (`EPatrolRouteType`). A point
/// without links always ends the follow.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, StateSerialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum PatrolRouteType {
  /// Ends the follow there.
  #[state(tag = 0)]
  Stop,
  /// Walks back the way it came.
  #[state(tag = 1)]
  #[default]
  Continue,
}

impl PatrolRouteType {
  /// Every route type, in console order.
  pub const ALL: [Self; 2] = [Self::Continue, Self::Stop];

  /// Returns the console name.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Stop => "stop",
      Self::Continue => "continue",
    }
  }

  /// Returns the route type named `name`, ignoring case.
  pub fn of_name(name: &str) -> Option<Self> {
    Self::ALL
      .into_iter()
      .find(|route_type| route_type.get_name().eq_ignore_ascii_case(name))
  }
}

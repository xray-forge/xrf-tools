use serde::{Deserialize, Serialize};
use xrf_game_archive::Archived;

/// What a patrol follower does at a point whose only link leads back where it came from, or which has none.
/// xray16: `EPatrolRouteType`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, Archived)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum PatrolRouteType {
  /// Ends the follow there.
  #[archived(tag = 0)]
  Stop,
  /// Walks on by the point's first link, back the way it came if that is the only one.
  #[archived(tag = 1)]
  #[default]
  Continue,
}

impl PatrolRouteType {
  /// Every route type, in console order.
  pub const ALL: [Self; 2] = [Self::Continue, Self::Stop];

  /// Returns its console name.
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

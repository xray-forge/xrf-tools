use serde::{Deserialize, Serialize};
use xrf_game_objects::{StateDigest, StateHasher};

/// What a patrol follower does at a point whose only link leads back where it came from, or which has none.
/// xray16: `EPatrolRouteType`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PatrolRouteType {
  /// Ends the follow there.
  Stop,
  /// Walks on by the point's first link, back the way it came if that is the only one.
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

impl StateDigest for PatrolRouteType {
  fn digest(&self, hasher: &mut StateHasher) {
    hasher.write_tag(match self {
      Self::Stop => 0,
      Self::Continue => 1,
    });
  }
}

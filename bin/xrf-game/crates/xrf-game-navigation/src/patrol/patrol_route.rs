use std::sync::Arc;

use xrf_game_objects::{StateDigest, StateHasher};

use crate::patrol::patrol_route_type::PatrolRouteType;

/// An object's place on the patrol it follows: the point it walks to and the one it came from.
/// xray16: `CPatrolPathManager`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PatrolRoute {
  /// Name of the spawn patrol followed.
  pub patrol: Arc<str>,
  /// Index of the point walked to.
  pub point: u32,
  /// Index of the point last reached; `None` on the way to the first.
  pub previous: Option<u32>,
  pub route_type: PatrolRouteType,
}

impl StateDigest for PatrolRoute {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      patrol,
      point,
      previous,
      route_type,
    } = self;

    patrol.as_ref().digest(hasher);
    point.digest(hasher);
    previous.digest(hasher);
    route_type.digest(hasher);
  }
}

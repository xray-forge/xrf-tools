use std::sync::Arc;

use xrf_game_contract::CreatureType;

/// Object that comes online at a jump's arrival, with the data that draws it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameArrivalObject {
  /// Visual of the object.
  pub visual: Arc<str>,
  /// Type of a creature; `None` for other objects.
  pub creature_type: Option<CreatureType>,
  /// Whether the object plays motions once online, so its skin is animated.
  pub is_animated: bool,
}

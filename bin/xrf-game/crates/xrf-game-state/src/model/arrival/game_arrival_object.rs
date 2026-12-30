use std::sync::Arc;

use xrf_game_contract::CreatureType;
use xrf_visual::ObjectLight;

/// Object that comes online at a jump's arrival, with the data that draws it.
#[derive(Clone, Debug, PartialEq)]
pub struct GameArrivalObject {
  /// Visual of the object; `None` for one that only gives light.
  pub visual: Option<Arc<str>>,
  /// Light that the object gives; `None` for one without.
  pub light: Option<Arc<ObjectLight>>,
  /// Type of a creature; `None` for other objects.
  pub creature_type: Option<CreatureType>,
  /// Whether the object plays motions once online or shows what is fitted to it, so its model keeps its skeleton.
  pub is_animated: bool,
}

impl GameArrivalObject {
  /// Returns whether the object shows in the scene, by its visual or its light.
  pub(crate) fn is_visible(&self) -> bool {
    self.visual.is_some() || self.light.is_some()
  }
}

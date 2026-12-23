use xrf_game_objects::ObjectId;

use crate::motion::animation_config::AnimationConfig;
use crate::motion::creature_motion::CreatureMotion;
use crate::state::animation_stores::AnimationStores;

/// Creatures' motion rows with the configs they are chosen by, as the game keeps them in its world and static data.
pub(crate) struct FixtureMotions {
  pub config: AnimationConfig,
  pub stores: AnimationStores,
  /// How fast every creature goes, in metres a second.
  pub speed: f32,
}

impl FixtureMotions {
  /// The motion of creature `id`; `None` for one that is offline or does not walk.
  pub(crate) fn get_motion(&self, id: ObjectId) -> Option<&CreatureMotion> {
    self.stores.motions.get(id)
  }
}

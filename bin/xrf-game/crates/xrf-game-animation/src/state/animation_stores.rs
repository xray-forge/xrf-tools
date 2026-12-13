use xrf_game_objects::{Archived, ObjectLifecycle};
use xrf_game_world::Store;

use crate::motion::creature_motion::CreatureMotion;
use crate::motion::creature_stride::CreatureStride;

/// Creatures' motions in the game world: the motion each online creature whose section walks plays, the death motions
/// of corpses taken offline, kept until they come back online so they hold the pose they fell to rather than falling
/// again, and where each creature stood at the last step.
#[derive(Clone, Debug, Default, PartialEq, Archived)]
pub struct AnimationStores {
  pub motions: Store<CreatureMotion>,
  pub corpses: Store<CreatureMotion>,
  pub strides: Store<CreatureStride>,
}

impl AnimationStores {
  /// Forgets the rows of objects released or taken offline at `tick`, keeping a corpse's death motion until it comes
  /// back and dropping it as its creature is released.
  pub fn forget(&mut self, lifecycle: &ObjectLifecycle, tick: u64) {
    for id in lifecycle.get_offline() {
      if let Some(motion) = self.motions.get(*id).filter(|motion| motion.cycle.is_death()) {
        self.corpses.insert(*id, motion.clone(), tick);
      }
    }

    self.corpses.forget(lifecycle);
    self.motions.forget_offline(lifecycle);
    self.motions.forget(lifecycle);
    self.strides.forget_offline(lifecycle);
    self.strides.forget(lifecycle);
  }
}

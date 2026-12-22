use xrf_game_archive::Archived;
use xrf_game_objects::ObjectLifecycle;
use xrf_game_world::{Online, Persistent, Store};

use crate::motion::creature_motion::CreatureMotion;
use crate::motion::creature_stride::CreatureStride;

/// Creatures' motions in the game world: the motion each online creature whose section walks plays, the death motions
/// of corpses taken offline, kept until they come back online so they hold the pose they fell to rather than falling
/// again, and where each creature stood at the last step.
#[derive(Clone, Debug, Default, PartialEq, Archived)]
pub struct AnimationStores {
  pub motions: Store<CreatureMotion, Online>,
  pub corpses: Store<CreatureMotion, Persistent>,
  pub strides: Store<CreatureStride, Online>,
}

impl AnimationStores {
  /// Forgets the rows of objects released or taken offline at `tick`, keeping the motion a corpse fell by or holds
  /// until it comes back and dropping it as its creature is released.
  pub fn forget(&mut self, lifecycle: &ObjectLifecycle, tick: u64) {
    let Self {
      motions,
      corpses,
      strides,
    } = self;

    for id in lifecycle.get_offline() {
      if let Some(motion) = motions
        .get(*id)
        .filter(|motion| motion.cycle.is_death() || motion.is_held())
      {
        corpses.insert(*id, motion.clone(), tick);
      }
    }

    corpses.forget(lifecycle);
    motions.forget(lifecycle);
    strides.forget(lifecycle);
  }
}

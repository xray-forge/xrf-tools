use xrf_game_objects::ObjectLifecycle;
use xrf_game_serialization::StateSerialize;
use xrf_game_world::{Online, Persistent, Store};

use crate::motion::creature_motion::CreatureMotion;

/// Motions of the creatures in the game world: the motion of each online creature whose section walks, and the death
/// motions of offline corpses. A corpse that comes back online holds its pose instead of falling again.
#[derive(Clone, Debug, Default, PartialEq, StateSerialize)]
pub struct AnimationStores {
  pub motions: Store<CreatureMotion, Online>,
  pub corpses: Store<CreatureMotion, Persistent>,
}

impl AnimationStores {
  /// Removes the rows of objects that were released or went offline at `tick`. The motion of a corpse stays until its
  /// creature is released.
  pub fn forget(&mut self, lifecycle: &ObjectLifecycle, tick: u64) {
    let Self { motions, corpses } = self;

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
  }
}

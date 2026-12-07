use xrf_game_objects::{ObjectLifecycle, StateDigest, StateHasher};
use xrf_game_world::Store;

use crate::wound::creature_wounds::CreatureWounds;

/// Creatures' condition beyond the registry's health in the game world: the last tick each spared creature takes no
/// harm until, past which harm reaches it again, each wounded online creature's open wounds, and the tick each creature
/// was set to no health outside a hit, whose death the next step tells as monolith's update kills a creature no longer
/// alive (`CEntityAlive::shedule_Update`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HealthStores {
  pub spared: Store<u64>,
  pub wounds: Store<CreatureWounds>,
  pub killed: Store<u64>,
}

impl HealthStores {
  /// Forgets the spans and pending deaths of released creatures, and the wounds of those released or gone offline, as
  /// an offline creature keeps no condition.
  pub fn forget(&mut self, lifecycle: &ObjectLifecycle) {
    self.spared.forget(lifecycle);
    self.wounds.forget(lifecycle);
    self.wounds.forget_offline(lifecycle);
    self.killed.forget(lifecycle);
  }
}

impl StateDigest for HealthStores {
  fn digest(&self, hasher: &mut StateHasher) {
    self.spared.digest(hasher);
    self.wounds.digest(hasher);
    self.killed.digest(hasher);
  }
}

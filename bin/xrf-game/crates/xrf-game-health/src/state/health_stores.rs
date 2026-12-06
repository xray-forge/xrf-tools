use xrf_game_objects::{ObjectLifecycle, StateDigest, StateHasher};
use xrf_game_world::Store;

use crate::wound::creature_wounds::CreatureWounds;

/// Creatures' condition beyond the registry's health in the game world: the last tick each spared creature takes no
/// harm until, past which harm reaches it again, and each wounded online creature's open wounds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HealthStores {
  pub spared: Store<u64>,
  pub wounds: Store<CreatureWounds>,
}

impl HealthStores {
  /// Forgets the spans of released creatures, and the wounds of those released or gone offline, as an offline creature
  /// keeps no condition.
  pub fn forget(&mut self, lifecycle: &ObjectLifecycle) {
    self.spared.forget(lifecycle);
    self.wounds.forget(lifecycle);
    self.wounds.forget_offline(lifecycle);
  }
}

impl StateDigest for HealthStores {
  fn digest(&self, hasher: &mut StateHasher) {
    self.spared.digest(hasher);
    self.wounds.digest(hasher);
  }
}

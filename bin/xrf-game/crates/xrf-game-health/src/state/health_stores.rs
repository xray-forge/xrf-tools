use xrf_game_archive::Archived;
use xrf_game_objects::ObjectLifecycle;
use xrf_game_world::{Online, Persistent, Store};

use crate::wound::creature_wounds::CreatureWounds;

/// Creatures' condition beyond the registry's health in the game world: the last tick each spared creature takes no
/// harm until, past which harm reaches it again, each wounded online creature's open wounds, each online creature
/// limping on low health or stamina, and the tick each creature was set to no health outside a hit, whose death the
/// next step tells as the engine's update kills a creature no longer alive (`CEntityAlive::shedule_Update`).
#[derive(Clone, Debug, Default, PartialEq, Archived)]
pub struct HealthStores {
  pub spared: Store<u64, Persistent>,
  pub wounds: Store<CreatureWounds, Online>,
  /// Unable to run (`m_bLimping`), a row for each creature that limps of low health or stamina.
  pub limping: Store<(), Online>,
  pub killed: Store<u64, Persistent>,
}

impl HealthStores {
  /// Forgets the spans and pending deaths of released creatures, and the wounds and limp of those released or gone
  /// offline, as an offline creature keeps no condition.
  pub fn forget(&mut self, lifecycle: &ObjectLifecycle) {
    let Self {
      spared,
      wounds,
      limping,
      killed,
    } = self;

    spared.forget(lifecycle);
    wounds.forget(lifecycle);
    limping.forget(lifecycle);
    killed.forget(lifecycle);
  }
}

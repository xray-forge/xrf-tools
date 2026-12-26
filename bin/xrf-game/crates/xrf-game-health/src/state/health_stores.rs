use xrf_game_archive::Archived;
use xrf_game_objects::ObjectLifecycle;
use xrf_game_world::{Online, Persistent, Store};

use crate::wound::creature_wounds::CreatureWounds;

/// Condition of the creatures in the game world beyond the health in the registry: spared creatures, open wounds,
/// limping creatures, and deaths to report.
///
/// A creature set to no health outside a hit has its death reported in the next step, as X-Ray's
/// `CEntityAlive::shedule_Update` does.
#[derive(Clone, Debug, Default, PartialEq, Archived)]
pub struct HealthStores {
  pub spared: Store<u64, Persistent>,
  pub wounds: Store<CreatureWounds, Online>,
  /// Creatures that limp from low health or stamina and cannot run (`m_bLimping`).
  pub limping: Store<(), Online>,
  pub killed: Store<u64, Persistent>,
}

impl HealthStores {
  /// Removes the spared times and pending deaths of released creatures, and the wounds and limps of those released or
  /// gone offline. An offline creature keeps no condition.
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

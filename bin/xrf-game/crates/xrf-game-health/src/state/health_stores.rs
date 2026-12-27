use xrf_game_objects::ObjectLifecycle;
use xrf_game_serialization::StateSerialize;
use xrf_game_world::{Online, Persistent, Store};

use crate::hit::last_hit::LastHit;
use crate::wound::creature_wounds::CreatureWounds;

/// Condition of the creatures in the game world beyond the health in the registry: spared creatures, open wounds,
/// last hits, limping creatures, and deaths to report.
///
/// A creature set to no health outside a hit has its death reported in the next step, as X-Ray's
/// `CEntityAlive::shedule_Update` does.
#[derive(Clone, Debug, Default, PartialEq, StateSerialize)]
pub struct HealthStores {
  pub spared: Store<u64, Persistent>,
  pub wounds: Store<CreatureWounds, Online>,
  /// Last hit on each creature that is alive, however long ago.
  pub last_hits: Store<LastHit, Online>,
  /// Creatures that limp from low health or stamina and cannot run (`m_bLimping`).
  pub limping: Store<(), Online>,
  pub killed: Store<u64, Persistent>,
}

impl HealthStores {
  /// Removes the spared times and pending deaths of released creatures, and the wounds, last hits and limps of those
  /// released or gone offline. An offline creature keeps no condition.
  pub fn forget(&mut self, lifecycle: &ObjectLifecycle) {
    let Self {
      spared,
      wounds,
      last_hits,
      limping,
      killed,
    } = self;

    spared.forget(lifecycle);
    wounds.forget(lifecycle);
    last_hits.forget(lifecycle);
    limping.forget(lifecycle);
    killed.forget(lifecycle);
  }
}

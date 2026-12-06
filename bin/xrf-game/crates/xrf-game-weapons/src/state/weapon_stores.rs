use xrf_game_objects::{ObjectId, ObjectLifecycle, StateDigest, StateHasher};
use xrf_game_world::Store;

use crate::state::weapon_holder::WeaponHolder;
use crate::state::weapon_item::WeaponItem;

/// The firearms' state in the game world: the clock their motions run on, every holder, and each online firearm's
/// fire mode and jam once drawn.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WeaponStores {
  /// Microseconds of loop time stepped, the clock motion starts and ends are on.
  pub now: u64,
  pub holders: Store<WeaponHolder>,
  pub items: Store<WeaponItem>,
}

impl WeaponStores {
  /// Forgets what objects released or gone offline kept, as their client objects go: a holder's row, a firearm's own
  /// state, and a holder's hand or recoil of that firearm.
  pub fn forget(&mut self, lifecycle: &ObjectLifecycle, tick: u64) {
    self.holders.forget(lifecycle);
    self.holders.forget_offline(lifecycle);
    self.items.forget(lifecycle);
    self.items.forget_offline(lifecycle);

    let gone: Vec<ObjectId> = lifecycle
      .get_released()
      .iter()
      .chain(lifecycle.get_offline())
      .copied()
      .collect();

    for (_, mut holder) in self.holders.iter_mut(tick) {
      let is_hand_gone: bool = holder.hand.as_ref().is_some_and(|hand| gone.contains(&hand.item));
      let is_recoil_gone: bool = holder.recoil.is_some_and(|recoil| gone.contains(&recoil.weapon));

      if is_hand_gone {
        holder.hand = None;
      }

      if is_recoil_gone {
        holder.recoil = None;
      }
    }
  }
}

impl StateDigest for WeaponStores {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { now, holders, items } = self;

    now.digest(hasher);
    holders.digest(hasher);
    items.digest(hasher);
  }
}

use xrf_game_archive::Archived;
use xrf_game_objects::{ObjectId, ObjectLifecycle};
use xrf_game_world::{Online, Store};

use crate::state::weapon_holder::WeaponHolder;
use crate::state::weapon_item::WeaponItem;

/// The firearms' state in the game world: the clock their motions run on, every holder, and each online firearm's
/// fire mode and jam once drawn.
#[derive(Clone, Debug, Default, PartialEq, Archived)]
pub struct WeaponStores {
  /// Microseconds of loop time stepped, the clock motion starts and ends are on.
  pub now: u64,
  pub holders: Store<WeaponHolder, Online>,
  pub items: Store<WeaponItem, Online>,
}

impl WeaponStores {
  /// Forgets what objects released or gone offline kept, as their client objects go: a holder's row, a firearm's own
  /// state, and a holder's hand or recoil of that firearm.
  pub fn forget(&mut self, lifecycle: &ObjectLifecycle, tick: u64) {
    let Self {
      // The clock motions run on, keyed by no object.
      now: _,
      holders,
      items,
    } = self;

    holders.forget(lifecycle);
    items.forget(lifecycle);

    let gone: Vec<ObjectId> = lifecycle
      .get_released()
      .iter()
      .chain(lifecycle.get_offline())
      .copied()
      .collect();

    for (_, mut holder) in holders.iter_mut(tick) {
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

use xrf_game_objects::{ObjectId, ObjectLifecycle};
use xrf_game_serialization::StateSerialize;
use xrf_game_world::{Online, Store};

use crate::state::weapon_holder::WeaponHolder;
use crate::state::weapon_item::WeaponItem;

/// State of the weapons in the game world: the clock of their motions, the holders, and the fire mode and jam of each
/// online weapon that was drawn.
#[derive(Clone, Debug, Default, PartialEq, StateSerialize)]
pub struct WeaponStores {
  /// Weapons clock in microseconds of loop time, on which motions start and end.
  pub now: u64,
  pub holders: Store<WeaponHolder, Online>,
  pub items: Store<WeaponItem, Online>,
}

impl WeaponStores {
  /// Removes the state of every object that was released or went offline: its row as a holder, its state as a weapon,
  /// and each holder's hand and recoil that use it. The hand that threw it stays.
  pub fn forget(&mut self, lifecycle: &ObjectLifecycle, tick: u64) {
    let Self {
      // The clock belongs to no object.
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
      // The hand that threw its weapon plays on without it.
      let is_hand_gone: bool = holder
        .hand
        .as_ref()
        .is_some_and(|hand| !hand.has_thrown() && gone.contains(&hand.item));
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

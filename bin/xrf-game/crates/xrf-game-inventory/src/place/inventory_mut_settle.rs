use xrf_game_objects::{ObjectId, ObjectLifecycle, ObjectRegistry};

use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_config::InventoryConfig;
use crate::inventory::inventory_mut::InventoryMut;
use crate::place::item_place::ItemPlace;

/// Counts of the items that one fit of a holder moved.
#[derive(Clone, Copy, Default)]
struct FitStats {
  /// Items without a place that got one.
  placed: usize,
  /// Items taken for good out of a slot that has no place for them.
  displaced: usize,
}

impl InventoryMut<'_> {
  /// Places every item of `owner` that has no place yet, in the registry's order, and settles the owner. Returns how
  /// many items it placed. An owner that wields what it takes has the first slotted one in hand.
  pub fn place_held(&mut self, registry: &ObjectRegistry, owner: ObjectId) -> usize {
    self.fit_held(registry, owner).placed
  }

  /// Settles every owner that an item left, by the changes of holders in `lifecycle`, and empties a hand whose slot the
  /// item left empty. What lies loose in an item takes the place that opened in it, as a load would put it. Whatever
  /// releases an item need not know that it was worn or in hand. Runs after
  /// [`InventoryStores::forget`](crate::InventoryStores::forget).
  pub fn settle_released(&mut self, registry: &ObjectRegistry, lifecycle: &ObjectLifecycle) {
    let mut owners: Vec<ObjectId> = lifecycle
      .get_transfers()
      .iter()
      .filter_map(|transfer| transfer.from)
      .collect();

    // What a bag carries leaves who carried it along with it.
    owners.dedup();

    for owner in owners {
      let in_hand: Option<ItemPlace> = self.get().get_active_slot(owner).map(ItemPlace::Slot);

      self.leave_hand(registry, owner, in_hand);
      self.settle(registry, owner);

      // An offline one waits until it comes online.
      if registry.is_online(owner) {
        self.fit_inside(registry, owner);
      }
    }
  }

  /// Places the items of every owner that came online, and those in an item that did, in the order of `lifecycle`, and
  /// returns how many it placed.
  pub fn place_online(&mut self, registry: &ObjectRegistry, lifecycle: &ObjectLifecycle) -> usize {
    lifecycle
      .get_online()
      .iter()
      .map(|holder| self.place_held(registry, *holder) + self.fit_inside(registry, *holder).placed)
      .sum()
  }

  /// Fits loaded rows to definitions that changed since, and returns a line for each kind of change. An online owner's
  /// items whose slot is gone are placed again, and what a slot has no place for any more goes to the pack. The same
  /// happens to an offline owner as it comes online. What an item has no place for stays in it, in none of its slots.
  pub fn reconcile(&mut self, registry: &ObjectRegistry) -> Vec<String> {
    let mut placed: usize = 0;
    let mut settled: usize = 0;
    let mut unfitted: usize = 0;

    for (holder, _) in registry.get_online().iter() {
      let held: FitStats = self.fit_held(registry, holder);
      let inside: FitStats = self.fit_inside(registry, holder);

      placed += held.placed + inside.placed;
      settled += held.displaced;
      unfitted += inside.displaced;
    }

    [
      (placed, "are placed again, as nothing declares the slots they were in"),
      (settled, "go to the pack, as their slots have no place for them"),
      (
        unfitted,
        "are loose in the item that holds them, as its slots have no place for them",
      ),
    ]
    .into_iter()
    .filter(|(count, _)| *count > 0)
    .map(|(count, change)| format!("{count} held items {change}"))
    .collect()
  }

  /// Settles who carries `holder`, or `holder` itself, when an item was put in, or left, a place of `holder` among
  /// `changed` whose items are worn.
  pub(crate) fn settle_worn(&mut self, registry: &ObjectRegistry, holder: ObjectId, changed: [Option<ItemPlace>; 2]) {
    let is_worn = |place: ItemPlace| match place {
      ItemPlace::Slot(slot) => self
        .config
        .slots
        .get(slot)
        .is_some_and(|slot| slot.worn_share.is_some()),
      ItemPlace::Pack => false,
    };

    if changed.into_iter().flatten().any(is_worn) {
      self.settle(registry, registry.find_carrier(holder).unwrap_or(holder));
    }
  }

  /// Moves to the pack what `owner` has no place for in its slots, the newest first to go, and returns how many items
  /// it moved. What an owner wears grants places and closes slots, so an item that goes may cost others their place. It
  /// does nothing to what keeps no inventory, as a box or a bag.
  pub(crate) fn settle(&mut self, registry: &ObjectRegistry, owner: ObjectId) -> usize {
    if self.get().find_inventory(registry, owner).is_none() {
      return 0;
    }

    let config: &InventoryConfig = self.config;
    let mut moved: usize = 0;

    // Each round that repeats moved an item to the pack, where it stays, so the rounds end.
    loop {
      let before: usize = moved;

      for (slot, _) in config.slots.iter() {
        for item in self.get().list_overfull(registry, owner, slot) {
          self.set_place(item, ItemPlace::Pack);
          self.leave_hand(registry, owner, Some(ItemPlace::Slot(slot)));
          moved += 1;
        }
      }

      if moved == before {
        return moved;
      }
    }
  }

  /// Places what `owner` holds without a place, then settles it once, so that nothing leaves a place granted by an item
  /// that is itself still to be placed.
  fn fit_held(&mut self, registry: &ObjectRegistry, owner: ObjectId) -> FitStats {
    let read: Inventory<'_> = self.get();

    if read.find_inventory(registry, owner).is_none() {
      return FitStats::default();
    }

    let unplaced: Vec<ObjectId> = read
      .iter_held(registry, owner)
      .filter(|item| read.get_place(*item).is_none())
      .collect();

    for item in &unplaced {
      self.put(registry, owner, *item);
    }

    FitStats {
      placed: unplaced.len(),
      displaced: self.settle(registry, owner),
    }
  }

  /// Fits what the item `holder` holds to its slots: takes out of them what they have no place for, and puts in what
  /// lies in none, unless the item has a container for it. It does nothing to a creature.
  fn fit_inside(&mut self, registry: &ObjectRegistry, holder: ObjectId) -> FitStats {
    let read: Inventory<'_> = self.get();

    if registry.get_children(holder).is_empty() || read.find_definition(registry, holder).is_none() {
      return FitStats::default();
    }

    let has_container: bool = read.find_container(registry, holder).is_some();
    let config: &InventoryConfig = self.config;
    let mut taken_out: Vec<ObjectId> = Vec::new();
    let mut placed: usize = 0;

    for (slot, _) in config.slots.iter() {
      for item in self.get().list_overfull(registry, holder, slot) {
        self.leave_place(registry, item);
        taken_out.push(item);
      }
    }

    if !has_container {
      for item in registry.get_children(holder) {
        if self.get().get_place(*item).is_none()
          && let Ok(Some(place)) = self.get().find_place_inside(registry, holder, *item)
        {
          self.set_place(*item, place);
          self.settle_worn(registry, holder, [Some(place), None]);
          placed += 1;
          taken_out.retain(|taken| taken != item);
        }
      }
    }

    FitStats {
      placed,
      displaced: taken_out.len(),
    }
  }
}

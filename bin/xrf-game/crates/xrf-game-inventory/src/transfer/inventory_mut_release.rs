use xrf_game_objects::{ObjectId, ObjectPlace, ObjectRegistry, TeleportCause};

use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_mut::InventoryMut;
use crate::place::item_place::ItemPlace;

impl InventoryMut<'_> {
  /// Releases `item` alone, as when it is used up or taken away. What it holds goes to the pack of its holder, into the
  /// box or bag that held it, or to the ground where it lay.
  ///
  /// `ObjectRegistry::release` instead releases an object with everything it carries, as a body goes.
  pub fn release_item(&mut self, registry: &mut ObjectRegistry, item: ObjectId) {
    let holder: Option<ObjectId> = registry.get_parent(item);
    let place: Option<ObjectPlace> = registry.get_place(item);
    let contents: Vec<ObjectId> = registry.get_children(item).to_vec();

    self.leave_place(registry, item);

    for content in contents {
      self.leave_place(registry, content);
      registry.transfer(content, holder, self.tick);

      let read: Inventory<'_> = self.get();

      match (holder, place) {
        (Some(holder), _)
          if read.find_inventory(registry, holder).is_some() && read.find_definition(registry, content).is_some() =>
        {
          self.set_place(content, ItemPlace::Pack);
        }
        (None, Some(place)) => {
          registry.teleport_to(content, place, TeleportCause::Drop);
        }
        _ => {}
      }
    }

    registry.release(item);
  }

  /// Releases `item` as [`Self::release_item`] does, once its owner used it up in hand. An owner whose hand is empty
  /// then takes in it what it held before, as after its last grenade.
  pub fn use_up(&mut self, registry: &mut ObjectRegistry, item: ObjectId) {
    let read: Inventory<'_> = self.get();
    let owner: Option<ObjectId> = registry
      .get_parent(item)
      .filter(|owner| registry.is_alive(*owner) && read.get_active_item(registry, *owner) == Some(item));

    self.release_item(registry, item);

    if let Some(owner) = owner
      && let Some(former) = self.stores.previous.get(owner).copied()
      && self.get().get_slot_item(registry, owner, former).is_some()
    {
      self.take_in_hand(owner, former);
    }
  }
}

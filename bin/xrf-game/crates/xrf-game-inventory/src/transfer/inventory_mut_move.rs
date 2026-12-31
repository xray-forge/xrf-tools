use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_mut::InventoryMut;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::item::item_definition::ItemDefinition;
use crate::place::item_place::ItemPlace;

/// Move of an item between the places of its owner that nothing refuses.
struct ItemMove {
  item: ObjectId,
  /// Place of the owner that it leaves; `None` for an item without one, as one in a bag.
  from: Option<ItemPlace>,
  to: ItemPlace,
  /// Item that it takes the place of, which goes to the pack.
  replaced: Option<ObjectId>,
}

impl InventoryMut<'_> {
  /// Moves `item`, which `owner` carries, to `place` (`CInventory::Slot`, `Belt`, `Ruck`). One in a bag leaves the bag.
  ///
  /// An item fits the slots that take one of its equip types. In a full slot of one place it takes the place of the
  /// item there, which goes to the pack (`CUIActorMenu::ToSlot`). An item of a drawn slot is taken into an empty hand.
  /// The hand empties when its slot does.
  ///
  /// When what `owner` wears changes, the items it has no place for any more go to the pack.
  ///
  /// # Errors
  ///
  /// Refuses an item `owner` does not carry, one already at `place`, a slot that does not take it, one without places,
  /// and a full one of several.
  pub fn move_to(
    &mut self,
    registry: &mut ObjectRegistry,
    owner: ObjectId,
    item: ObjectId,
    place: ItemPlace,
  ) -> Result<(), InventoryRefusal> {
    if !registry.is_carrying(owner, item) {
      return Err(InventoryRefusal::NotHeld);
    }

    if registry.get_parent(item) == Some(owner) {
      return self.move_held(registry, owner, item, place);
    }

    // Nothing is refused from here on. An item worn in what it leaves may take the place it goes to with it, so what is
    // over then goes to the pack, the item too.
    let planned: ItemMove = self.plan_move(registry, owner, item, place)?;

    self.leave_place(registry, item);
    registry.transfer(item, Some(owner), self.tick);
    self.apply_move(registry, owner, &planned);
    self.settle(registry, owner);

    Ok(())
  }

  /// Moves `item`, which `owner` holds itself, as [`Self::move_to`] does.
  pub(crate) fn move_held(
    &mut self,
    registry: &ObjectRegistry,
    owner: ObjectId,
    item: ObjectId,
    place: ItemPlace,
  ) -> Result<(), InventoryRefusal> {
    let planned: ItemMove = self.plan_move(registry, owner, item, place)?;

    self.apply_move(registry, owner, &planned);
    self.settle_worn(registry, owner, [planned.from, Some(planned.to)]);

    Ok(())
  }

  /// Returns the move of `item`, which `owner` carries, to `place`.
  ///
  /// # Errors
  ///
  /// Refuses an item that is there already, an owner without an inventory, an object that is no item, a slot that does
  /// not take it, and what [`Inventory::find_replaced`] refuses.
  fn plan_move(
    &self,
    registry: &ObjectRegistry,
    owner: ObjectId,
    item: ObjectId,
    place: ItemPlace,
  ) -> Result<ItemMove, InventoryRefusal> {
    let read: Inventory<'_> = self.get();
    let from: Option<ItemPlace> = read
      .get_place(item)
      .filter(|_| registry.get_parent(item) == Some(owner));

    if from == Some(place) {
      return Err(InventoryRefusal::AlreadyThere);
    }

    read.require_inventory(registry, owner)?;

    let definition: &ItemDefinition = read.require_definition(registry, item)?;
    let replaced: Option<ObjectId> = match place {
      ItemPlace::Slot(slot) => {
        self
          .config
          .slots
          .get(slot)
          .filter(|slot| slot.is_taking(definition))
          .ok_or(InventoryRefusal::SlotRefused)?;

        read.find_replaced(registry, owner, slot, item)?
      }
      ItemPlace::Pack => None,
    };

    Ok(ItemMove {
      item,
      from,
      to: place,
      replaced,
    })
  }

  /// Makes `planned` between the places of `owner`, which holds the item itself by now. The hand empties or fills with
  /// their slots.
  fn apply_move(&mut self, registry: &ObjectRegistry, owner: ObjectId, planned: &ItemMove) {
    if let Some(replaced) = planned.replaced {
      self.set_place(replaced, ItemPlace::Pack);
    }

    self.set_place(planned.item, planned.to);
    self.leave_hand(registry, owner, planned.from);

    if let ItemPlace::Slot(slot) = planned.to {
      self.take_in_hand(owner, slot);
    }
  }
}

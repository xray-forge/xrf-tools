use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_mut::InventoryMut;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::item::item_definition::ItemDefinition;
use crate::quick::quick_slot_change::QuickSlotChange;
use crate::quick::quick_slots::QuickSlots;

impl InventoryMut<'_> {
  /// Sets `owner`'s quick slot as `change` says, naming a section or emptying it, as the actor menu drops an eatable on
  /// the quick slot (`CUIActorMenu::ToQuickSlot`); an owner left with no slot named keeps no row.
  ///
  /// # Errors
  ///
  /// Refuses an owner keeping no inventory, a quick slot that is not, a section that makes no inventory item, and one
  /// that is not eatable.
  pub fn set_quick(
    &mut self,
    registry: &ObjectRegistry,
    owner: ObjectId,
    change: QuickSlotChange,
  ) -> Result<(), InventoryRefusal> {
    let QuickSlotChange { slot, section } = change;

    Inventory::find_owner(registry, owner).ok_or(InventoryRefusal::NoOwner)?;

    let index: usize = QuickSlots::find_index(slot).ok_or(InventoryRefusal::NoQuickSlot)?;

    if let Some(section) = &section {
      let definition: &ItemDefinition = self.items.get(section).ok_or(InventoryRefusal::NoItem)?;

      if definition.usage.is_none() {
        return Err(InventoryRefusal::CannotUse);
      }
    }

    let mut slots: QuickSlots = self.stores.quick.get(owner).cloned().unwrap_or_default();

    slots.sections[index] = section;

    if slots.is_empty() {
      self.stores.quick.remove(owner);
    } else {
      self.stores.quick.insert(owner, slots, self.tick);
    }

    Ok(())
  }
}

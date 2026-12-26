use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_mut::InventoryMut;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::item::item_definition::ItemDefinition;
use crate::quick::quick_slot_change::QuickSlotChange;
use crate::quick::quick_slots::QuickSlots;

impl InventoryMut<'_> {
  /// Sets the quick slot of `owner` that `change` names, or empties it (`CUIActorMenu::ToQuickSlot`). An owner whose
  /// quick slots are all empty keeps no row.
  ///
  /// # Errors
  ///
  /// Refuses an owner without an inventory, an unknown quick slot, and a section that makes no inventory item or no
  /// eatable one.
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

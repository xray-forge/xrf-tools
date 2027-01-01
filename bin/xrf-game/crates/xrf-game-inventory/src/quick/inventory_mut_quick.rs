use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::inventory::inventory_error::InventoryError;
use crate::inventory::inventory_mut::InventoryMut;
use crate::item::item_definition::ItemDefinition;
use crate::quick::quick_slot_change::QuickSlotChange;
use crate::quick::quick_slots::QuickSlots;

impl InventoryMut<'_> {
  /// Sets the quick slot of `owner` that `change` names, or empties it (`CUIActorMenu::ToQuickSlot`). An owner whose
  /// quick slots are all empty keeps no row.
  ///
  /// # Errors
  ///
  /// Refuses an owner without an inventory, an unknown quick slot, and an entity that makes no inventory item or no
  /// eatable one.
  pub fn set_quick(
    &mut self,
    registry: &ObjectRegistry,
    owner: ObjectId,
    change: QuickSlotChange,
  ) -> Result<(), InventoryError> {
    let QuickSlotChange { slot, entity } = change;

    self.get().require_inventory(registry, owner)?;

    let index: usize = QuickSlots::find_index(slot).ok_or(InventoryError::NoQuickSlot)?;

    if let Some(entity) = &entity {
      let definition: &ItemDefinition = self.items.get(entity).ok_or(InventoryError::NoItem)?;

      if definition.usage.is_none() {
        return Err(InventoryError::CannotUse);
      }
    }

    let mut slots: QuickSlots = self.stores.quick.get(owner).cloned().unwrap_or_default();

    slots.entities[index] = entity;

    if slots.is_empty() {
      self.stores.quick.remove(owner);
    } else {
      self.stores.quick.insert(owner, slots, self.tick);
    }

    Ok(())
  }
}

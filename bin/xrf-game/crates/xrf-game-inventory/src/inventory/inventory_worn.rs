use xrf_game_attributes::{AttributeModifier, AttributeSource, SourcedModifier};
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_config::InventoryConfig;
use crate::item::item_place::ItemPlace;
use crate::item::worn_item::WornItem;

impl Inventory<'_> {
  /// Slots of gear that is worn. Items in the others are carried or held.
  const WORN_SLOTS: [u8; 3] = [
    InventoryConfig::OUTFIT_SLOT,
    InventoryConfig::HELMET_SLOT,
    InventoryConfig::BACKPACK_SLOT,
  ];

  /// Returns the items that `owner` wears, in the registry's order.
  pub fn list_worn(self, registry: &ObjectRegistry, owner: ObjectId) -> impl Iterator<Item = WornItem> {
    registry.get_children(owner).iter().filter_map(move |item| {
      let place: ItemPlace = self.get_place(*item)?;
      let share: f32 = match place {
        ItemPlace::Belt => registry.get_items().get(*item).map_or(1.0, |row| row.condition),
        ItemPlace::Slot(slot) if Self::WORN_SLOTS.contains(&slot) => 1.0,
        ItemPlace::Slot(_) | ItemPlace::Ruck => return None,
      };

      Some(WornItem {
        item: *item,
        place,
        share,
      })
    })
  }
}

impl AttributeSource for Inventory<'_> {
  /// Visits the modifiers of each worn item, by the part of them that counts. An offline owner wears nothing, as places
  /// are kept for the online world alone.
  fn visit_modifiers(&self, objects: &ObjectRegistry, creature: ObjectId, visit: &mut dyn FnMut(SourcedModifier)) {
    for worn in self.list_worn(objects, creature) {
      let modifiers: &[AttributeModifier] = objects
        .get_records()
        .get(worn.item)
        .map_or(&[], |record| self.items.get_worn_modifiers(&record.entity));

      for modifier in modifiers {
        visit(SourcedModifier {
          source: worn.item,
          modifier: modifier.scale(worn.share),
        });
      }
    }
  }
}

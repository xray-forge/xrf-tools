use xrf_game_attributes::{AttributeModifier, AttributeSource, SourcedModifier};
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::inventory::inventory::Inventory;
use crate::item::item_entry::ItemEntry;
use crate::item::item_place::ItemPlace;
use crate::item::worn_item::WornItem;
use crate::slot::worn_share::WornShare;

impl Inventory<'_> {
  /// Returns the items that `owner` wears, in the order of their slots, and in a slot in the order it was filled. The
  /// same gear so adds up alike, whatever was picked up first.
  pub fn list_worn(self, registry: &ObjectRegistry, owner: ObjectId) -> Vec<WornItem> {
    let mut worn: Vec<(u64, WornItem)> = registry
      .get_children(owner)
      .iter()
      .filter_map(|item| {
        let ItemEntry {
          place: ItemPlace::Slot(slot),
          order,
        } = *self.stores.places.get(*item)?
        else {
          return None;
        };
        let share: f32 = match self.config.slots.get(slot)?.worn_share? {
          WornShare::Full => 1.0,
          WornShare::Condition => registry.get_items().get(*item).map_or(1.0, |row| row.condition),
        };

        Some((
          order,
          WornItem {
            item: *item,
            slot,
            share,
          },
        ))
      })
      .collect();

    worn.sort_by_key(|(order, worn)| (worn.slot, *order));

    worn.into_iter().map(|(_, worn)| worn).collect()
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

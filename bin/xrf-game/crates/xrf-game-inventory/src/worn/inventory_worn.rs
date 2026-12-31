use xrf_game_attributes::{AttributeModifier, AttributeSource, SourcedModifier};
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::inventory::inventory::Inventory;
use crate::place::item_entry::ItemEntry;
use crate::place::item_place::ItemPlace;
use crate::worn::worn_item::WornItem;
use crate::worn::worn_share::WornShare;

impl Inventory<'_> {
  /// Returns the items that `owner` wears, in the order of their slots, and in a slot in the order it was filled. The
  /// same gear so adds up alike, whatever was picked up first. An item in a slot of a worn one is worn with it, as a
  /// plate in its carrier. An owner may be an item, which wears what is fitted in it, as a weapon its attachments.
  pub fn list_worn(self, registry: &ObjectRegistry, owner: ObjectId) -> Vec<WornItem> {
    let mut worn: Vec<(u64, WornItem)> = self.iter_worn(registry, owner).collect();
    let mut next: usize = 0;

    // The list grows by what is worn in each item on it.
    while let Some((_, holder)) = worn.get(next) {
      let holder: ObjectId = holder.item;

      worn.extend(self.iter_worn(registry, holder));
      next += 1;
    }

    worn.sort_by_key(|(order, worn)| (worn.slot, *order));

    worn.into_iter().map(|(_, worn)| worn).collect()
  }

  /// Returns what is in the slots of `holder` itself that have a `worn_share`, each with the order it was placed in.
  fn iter_worn(self, registry: &ObjectRegistry, holder: ObjectId) -> impl Iterator<Item = (u64, WornItem)> {
    registry.get_children(holder).iter().filter_map(move |item| {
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
  }
}

impl AttributeSource for Inventory<'_> {
  /// Visits the modifiers of each worn item, by the part of them that counts.
  fn visit_modifiers(&self, objects: &ObjectRegistry, wearer: ObjectId, visit: &mut dyn FnMut(SourcedModifier)) {
    for worn in self.list_worn(objects, wearer) {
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

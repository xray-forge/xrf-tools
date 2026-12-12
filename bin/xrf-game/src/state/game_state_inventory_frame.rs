use xrf_game_inventory::{Inventory, ItemPlace, QuickSlots};
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::state::game_inventory_frame::GameInventoryFrame;
use crate::state::game_item_frame::GameItemFrame;
use crate::state::game_quick_frame::GameQuickFrame;
use crate::state::game_state::GameState;

impl GameState {
  /// `owner`'s inventory for the frame and `inventory`: its items, hand, quick slots and weights, its carry limit as
  /// stamina weighs it, boosts included. Empty for an object that holds nothing.
  pub(crate) fn get_inventory_frame(&self, owner: ObjectId) -> GameInventoryFrame {
    let objects: &ObjectRegistry = &self.world.objects;
    let inventory: Inventory<'_> = self.get_inventory();

    GameInventoryFrame {
      items: inventory
        .list(objects, owner)
        .into_iter()
        .map(|(item, place)| self.get_item_frame(item, Some(place)))
        .collect(),
      active_slot: inventory.get_active_slot(owner),
      quick: self.get_quick_frames(owner),
      weight_kg: inventory.get_weight(objects, owner),
      max_weight_kg: self.get_load(owner).max_carry,
    }
  }

  /// `item` for a frame, standing at `place`: its section, weight and, for an eatable, its uses left.
  pub(crate) fn get_item_frame(&self, item: ObjectId, place: Option<ItemPlace>) -> GameItemFrame {
    let objects: &ObjectRegistry = &self.world.objects;
    let inventory: Inventory<'_> = self.get_inventory();

    GameItemFrame {
      id: item,
      section: objects
        .get_records()
        .get(item)
        .map(|record| record.section.clone())
        .unwrap_or_default(),
      place,
      weight_kg: inventory.get_item_weight(objects, item),
      uses_left: inventory
        .find_config(objects, item)
        .and_then(|config| config.usage.as_ref())
        .map(|_| inventory.get_uses_left(objects, item)),
    }
  }

  /// `owner`'s quick slots that name a section, in slot order, each with how many of it the owner holds.
  fn get_quick_frames(&self, owner: ObjectId) -> Vec<GameQuickFrame> {
    let inventory: Inventory<'_> = self.get_inventory();

    (1..=QuickSlots::COUNT as u8)
      .filter_map(|slot| {
        let section: &str = inventory.get_quick_section(owner, slot).ok()?;

        Some(GameQuickFrame {
          slot,
          section: String::from(section),
          count: inventory.count_section(&self.world.objects, owner, section),
        })
      })
      .collect()
  }
}

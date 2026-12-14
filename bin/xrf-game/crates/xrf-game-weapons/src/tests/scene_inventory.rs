use xrf_collections::HashMap;
use xrf_game_objects::{ObjectAmmo, ObjectId, ObjectItem, ObjectPlace, ObjectRecord, ObjectRegistry, ObjectSwitching};
use xrf_spawn::ClsId;

use crate::inventory::holder_inventory::HolderInventory;

/// The scene's holders' inventories as far as the weapons reach them: a hand per holder that the test fills, each
/// holder's children as what it carries, and box sizes by section, a box given full as the game's inventory makes one.
/// It places nothing, so an item is in hand only once the test puts it there.
#[derive(Debug, Default)]
pub(crate) struct SceneInventory {
  /// Each holder's item in hand, empty once the holder no longer holds it.
  hands: HashMap<ObjectId, ObjectId>,
  /// Rounds a box of each ammo section holds.
  box_sizes: HashMap<String, u16>,
  /// The tick a given box is handed to its holder at.
  pub(crate) tick: u64,
}

impl SceneInventory {
  /// Empty hands, boxing each ammo section by `box_sizes`.
  pub(crate) fn new(box_sizes: HashMap<String, u16>) -> Self {
    Self {
      box_sizes,
      ..Self::default()
    }
  }

  /// Puts `item` in `holder`'s hand.
  pub(crate) fn activate(&mut self, holder: ObjectId, item: ObjectId) {
    self.hands.insert(holder, item);
  }
}

impl HolderInventory for SceneInventory {
  fn get_active_item(&self, objects: &ObjectRegistry, holder: ObjectId) -> Option<ObjectId> {
    self
      .hands
      .get(&holder)
      .copied()
      .filter(|item| objects.get_parent(*item) == Some(holder))
  }

  fn list_items(&self, objects: &ObjectRegistry, holder: ObjectId) -> Vec<ObjectId> {
    objects.get_children(holder).to_vec()
  }

  fn get_box_size(&self, section: &str) -> Option<u16> {
    self.box_sizes.get(section).copied()
  }

  fn give(&mut self, objects: &mut ObjectRegistry, holder: ObjectId, section: &str) -> Option<ObjectId> {
    let rounds: u16 = self.get_box_size(section)?;
    let place: ObjectPlace = objects.get_place(holder)?;
    let item: ObjectId = objects.create(
      ObjectRecord {
        section: String::from(section),
        name: String::from(section),
        class: ClsId::AmmoS,
        position: place.position,
        direction: place.direction,
        game_vertex: place.game_vertex,
        level_vertex: place.level_vertex,
        story_id: None,
        spawn_id: ObjectRecord::NO_SPAWN_ID,
        switching: ObjectSwitching::ByDistance,
      },
      place.level,
    )?;

    objects.set_item(
      item,
      ObjectItem {
        condition: ObjectItem::NEW_CONDITION,
      },
    );
    objects.set_ammo(item, ObjectAmmo { rounds });
    objects.transfer(item, Some(holder), self.tick);

    Some(item)
  }
}

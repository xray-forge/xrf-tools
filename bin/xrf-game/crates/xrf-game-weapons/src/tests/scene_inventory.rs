use xray_spawn::{ClsId, SpawnId};
use xrf_collections::HashMap;
use xrf_game_objects::{ObjectAmmo, ObjectId, ObjectItem, ObjectPlace, ObjectRecord, ObjectRegistry, ObjectSwitching};

use crate::inventory::holder_inventory::HolderInventory;

/// Inventories of the scene's holders, as far as the weapons use them. An item is in hand only once a test puts it
/// there.
#[derive(Debug, Default)]
pub(crate) struct SceneInventory {
  hands: HashMap<ObjectId, ObjectId>,
  box_sizes: HashMap<String, u16>,
  pub(crate) tick: u64,
}

impl SceneInventory {
  pub(crate) fn new(box_sizes: HashMap<String, u16>) -> Self {
    Self {
      box_sizes,
      ..Self::default()
    }
  }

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
        spawn_id: SpawnId::NONE,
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

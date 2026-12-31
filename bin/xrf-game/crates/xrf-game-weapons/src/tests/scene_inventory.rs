use xrf_collections::HashMap;
use xrf_game_attributes::{AttributeSource, SourcedModifier};
use xrf_game_objects::{
  EntityName, ObjectAmmo, ObjectId, ObjectItem, ObjectPlace, ObjectRecord, ObjectRegistry, ObjectSwitching,
};

use crate::inventory::holder_inventory::HolderInventory;

/// Inventories of the scene's holders, as far as the weapons use them. An item is in hand only once a test puts it
/// there.
#[derive(Debug, Default)]
pub(crate) struct SceneInventory {
  hands: HashMap<ObjectId, ObjectId>,
  box_sizes: HashMap<EntityName, u16>,
  /// Items that lie loose in what they are in. Any other in a weapon is fitted.
  pub(crate) loose: Vec<ObjectId>,
  /// Modifiers of what each weapon and each holder wears.
  pub(crate) worn: HashMap<ObjectId, Vec<SourcedModifier>>,
  pub(crate) tick: u64,
}

impl SceneInventory {
  pub(crate) fn new(box_sizes: HashMap<EntityName, u16>) -> Self {
    Self {
      box_sizes,
      ..Self::default()
    }
  }

  pub(crate) fn activate(&mut self, holder: ObjectId, item: ObjectId) {
    self.hands.insert(holder, item);
  }
}

impl AttributeSource for SceneInventory {
  fn visit_modifiers(&self, _: &ObjectRegistry, wearer: ObjectId, visit: &mut dyn FnMut(SourcedModifier)) {
    self.worn.get(&wearer).into_iter().flatten().copied().for_each(visit);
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

  fn list_ready(&self, objects: &ObjectRegistry, holder: ObjectId) -> Vec<ObjectId> {
    objects.get_children(holder).to_vec()
  }

  fn list_fitted(&self, objects: &ObjectRegistry, weapon: ObjectId) -> Vec<ObjectId> {
    let mut fitted: Vec<ObjectId> = objects.get_children(weapon).to_vec();
    let mut next: usize = 0;

    while let Some(item) = fitted.get(next).copied() {
      fitted.extend(objects.get_children(item));
      next += 1;
    }

    fitted.retain(|item| !self.loose.contains(item));

    fitted
  }

  fn get_box_size(&self, entity: &EntityName) -> Option<u16> {
    self.box_sizes.get(entity).copied()
  }

  fn give(&mut self, objects: &mut ObjectRegistry, holder: ObjectId, entity: &EntityName) -> Option<ObjectId> {
    let rounds: u16 = self.get_box_size(entity)?;
    let place: ObjectPlace = objects.get_place(holder)?;
    let item: ObjectId = objects.create(
      ObjectRecord {
        entity: entity.clone(),
        name: entity.to_string(),
        position: place.position,
        direction: place.direction,
        game_vertex: place.game_vertex,
        placement: None,
        story_id: None,
        switching: ObjectSwitching::ByDistance,
        is_level_scoped: false,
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

  fn use_up(&mut self, objects: &mut ObjectRegistry, item: ObjectId) {
    objects.release(item);
  }
}

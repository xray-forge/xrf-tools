use xrf_collections::BTreeMap;
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::equipment::creature_equipment::CreatureEquipment;
use crate::tests::scene_worn::SceneWorn;

#[derive(Debug, Default)]
pub(crate) struct SceneEquipment {
  pub(crate) worn: BTreeMap<ObjectId, SceneWorn>,
}

impl CreatureEquipment for SceneEquipment {
  fn get_outfit(&self, _: &ObjectRegistry, wearer: ObjectId) -> Option<ObjectId> {
    self.worn.get(&wearer).and_then(|worn| worn.outfit)
  }

  fn get_helmet(&self, _: &ObjectRegistry, wearer: ObjectId) -> Option<ObjectId> {
    self.worn.get(&wearer).and_then(|worn| worn.helmet)
  }
}

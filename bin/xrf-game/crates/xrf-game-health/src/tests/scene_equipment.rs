use xrf_collections::BTreeMap;
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::equipment::creature_equipment::CreatureEquipment;
use crate::tests::scene_worn::SceneWorn;

#[derive(Debug, Default)]
pub(crate) struct SceneEquipment {
  pub(crate) worn: BTreeMap<ObjectId, SceneWorn>,
}

impl CreatureEquipment for SceneEquipment {
  fn list_worn(&self, _: &ObjectRegistry, wearer: ObjectId) -> Vec<ObjectId> {
    let worn: SceneWorn = self.worn.get(&wearer).copied().unwrap_or_default();

    worn.outfit.into_iter().chain(worn.helmet).collect()
  }
}

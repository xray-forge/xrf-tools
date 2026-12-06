use std::collections::BTreeMap;

use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::equipment::creature_equipment::CreatureEquipment;

/// What each scene creature wears, set by the test.
#[derive(Debug, Default)]
pub(crate) struct SceneEquipment {
  /// Each wearer's outfit and helmet.
  pub(crate) worn: BTreeMap<ObjectId, (Option<ObjectId>, Option<ObjectId>)>,
}

impl CreatureEquipment for SceneEquipment {
  fn get_outfit(&self, _: &ObjectRegistry, wearer: ObjectId) -> Option<ObjectId> {
    self.worn.get(&wearer).and_then(|(outfit, _)| *outfit)
  }

  fn get_helmet(&self, _: &ObjectRegistry, wearer: ObjectId) -> Option<ObjectId> {
    self.worn.get(&wearer).and_then(|(_, helmet)| *helmet)
  }
}

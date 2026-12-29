use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_objects::EntityName;

use crate::gait::creature_gait::CreatureGait;

/// Gait of every creature that walks, by entity, read once at a game's start and shared.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(transparent)]
pub struct CreatureGaits {
  entities: BTreeMap<EntityName, CreatureGait>,
}

impl CreatureGaits {
  pub fn new(entities: BTreeMap<EntityName, CreatureGait>) -> Self {
    Self { entities }
  }

  /// Returns the gait of creatures of `entity`, or `None` for one that does not walk.
  pub fn get(&self, entity: &EntityName) -> Option<&CreatureGait> {
    self.entities.get(entity)
  }
}

use std::sync::Arc;

use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};

use crate::creature::creature_inventory_definition::CreatureInventoryDefinition;

/// Inventory of each creature that has one, by entity.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(transparent)]
pub struct CreatureInventories {
  entities: BTreeMap<EntityName, Arc<CreatureInventoryDefinition>>,
}

impl CreatureInventories {
  /// Creates a table of `inventories` by entity.
  pub fn new(inventories: impl IntoIterator<Item = (EntityName, Arc<CreatureInventoryDefinition>)>) -> Self {
    Self {
      entities: inventories.into_iter().collect(),
    }
  }

  /// Returns the inventory of creatures of `entity`, or `None` for an entity whose objects keep none.
  pub fn get(&self, entity: &EntityName) -> Option<&CreatureInventoryDefinition> {
    self.entities.get(entity).map(Arc::as_ref)
  }

  /// Returns the inventory of object `id`, or `None` for one that does not exist or keeps none.
  pub fn find(&self, objects: &ObjectRegistry, id: ObjectId) -> Option<&CreatureInventoryDefinition> {
    self.get(&objects.get_records().get(id)?.entity)
  }

  pub fn len(&self) -> usize {
    self.entities.len()
  }

  pub fn is_empty(&self) -> bool {
    self.entities.is_empty()
  }
}

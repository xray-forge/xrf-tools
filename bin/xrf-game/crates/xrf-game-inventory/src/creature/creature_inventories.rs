use std::sync::Arc;

use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::creature::creature_inventory_definition::CreatureInventoryDefinition;

/// Inventory of each creature section that has one.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(transparent)]
pub struct CreatureInventories {
  sections: BTreeMap<String, Arc<CreatureInventoryDefinition>>,
}

impl CreatureInventories {
  /// Creates a table of `inventories` by section.
  pub fn new(inventories: impl IntoIterator<Item = (String, Arc<CreatureInventoryDefinition>)>) -> Self {
    Self {
      sections: inventories.into_iter().collect(),
    }
  }

  /// Returns the inventory of creatures of `section`, or `None` for a section whose objects keep none.
  pub fn get(&self, section: &str) -> Option<&CreatureInventoryDefinition> {
    self.sections.get(section).map(Arc::as_ref)
  }

  /// Returns the inventory of object `id`, or `None` for one that does not exist or keeps none.
  pub fn find(&self, objects: &ObjectRegistry, id: ObjectId) -> Option<&CreatureInventoryDefinition> {
    self.get(&objects.get_records().get(id)?.section)
  }

  pub fn len(&self) -> usize {
    self.sections.len()
  }

  pub fn is_empty(&self) -> bool {
    self.sections.is_empty()
  }
}

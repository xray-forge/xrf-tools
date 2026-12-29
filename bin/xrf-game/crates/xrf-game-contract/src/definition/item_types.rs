use serde::Serialize;
use xrf_collections::HashMap;
use xrf_game_objects::EntityName;

use crate::definition::item_type::ItemType;

/// Type of every item the tree defines, by entity, for the systems that ask nothing else of an item.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub struct ItemTypes {
  entities: HashMap<EntityName, ItemType>,
}

impl ItemTypes {
  /// Creates a table of `types` by entity.
  pub fn new(types: impl IntoIterator<Item = (EntityName, ItemType)>) -> Self {
    Self {
      entities: types.into_iter().collect(),
    }
  }

  /// Returns the type of items of `entity`, or `None` for an entity that is no item.
  pub fn get(&self, entity: &EntityName) -> Option<ItemType> {
    self.entities.get(entity).copied()
  }

  /// Returns the entity of every item, in no order.
  pub fn list_entities(&self) -> impl Iterator<Item = &EntityName> {
    self.entities.keys()
  }
}

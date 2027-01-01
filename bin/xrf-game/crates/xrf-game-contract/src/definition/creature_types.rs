use serde::Serialize;
use xrf_collections::HashMap;
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};

use crate::definition::creature_type::CreatureType;

/// Type of every creature the tree defines, by entity, read once at a game's start and shared by its systems.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub struct CreatureTypes {
  entities: HashMap<EntityName, CreatureType>,
}

impl CreatureTypes {
  /// Creates a table of `types` by entity.
  pub fn new(types: impl IntoIterator<Item = (EntityName, CreatureType)>) -> Self {
    Self {
      entities: types.into_iter().collect(),
    }
  }

  /// Returns the type of creatures of `entity`, or `None` for an entity that is no creature.
  pub fn get(&self, entity: &EntityName) -> Option<CreatureType> {
    self.entities.get(entity).copied()
  }

  /// Returns whether a creature of `entity` can be made in play: a monster or a stalker.
  pub fn is_spawned(&self, entity: &EntityName) -> bool {
    matches!(self.get(entity), Some(CreatureType::Monster | CreatureType::Stalker))
  }

  /// Returns the type of object `id`, or `None` for one that does not exist or is no creature.
  pub fn find(&self, objects: &ObjectRegistry, id: ObjectId) -> Option<CreatureType> {
    self.get(&objects.get_records().get(id)?.entity)
  }

  pub fn len(&self) -> usize {
    self.entities.len()
  }

  pub fn is_empty(&self) -> bool {
    self.entities.is_empty()
  }
}

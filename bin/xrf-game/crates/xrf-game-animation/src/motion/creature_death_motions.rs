use std::sync::Arc;

use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_objects::EntityName;

/// Death motions of creatures by entity (`random_death_animations`), read once at a game's start and shared.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct CreatureDeathMotions {
  entities: BTreeMap<EntityName, Vec<Arc<str>>>,
}

impl CreatureDeathMotions {
  /// Key of a section's death motions, read by X-Ray's `death_anims::setup`.
  pub const RANDOM_KEY: &'static str = "random_death_animations";

  /// Creates the table from the entities that name at least one motion.
  pub fn new(entities: BTreeMap<EntityName, Vec<Arc<str>>>) -> Self {
    Self { entities }
  }

  /// Returns the death motions of creatures of `entity`. The list is empty for an entity that names none.
  pub fn get(&self, entity: &EntityName) -> &[Arc<str>] {
    self.entities.get(entity).map_or(&[], Vec::as_slice)
  }

  /// Returns the number of entities with death motions.
  pub fn len(&self) -> usize {
    self.entities.len()
  }

  pub fn is_empty(&self) -> bool {
    self.entities.is_empty()
  }
}

use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_objects::EntityName;

use crate::definition::defined_creature::DefinedCreature;

/// Creatures of a game by entity, with the definitions that weigh their hits.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(transparent)]
pub struct DefinedCreatures {
  creatures: BTreeMap<EntityName, DefinedCreature>,
}

impl DefinedCreatures {
  /// Creates a table of `creatures` by entity.
  pub fn new(creatures: impl IntoIterator<Item = (EntityName, DefinedCreature)>) -> Self {
    Self {
      creatures: creatures.into_iter().collect(),
    }
  }

  /// Returns the creature of `entity`, or `None` for an entity that is no creature's. Hits on such an object are
  /// dropped.
  pub fn get(&self, entity: &EntityName) -> Option<&DefinedCreature> {
    self.creatures.get(entity)
  }

  pub fn len(&self) -> usize {
    self.creatures.len()
  }

  pub fn is_empty(&self) -> bool {
    self.creatures.is_empty()
  }
}

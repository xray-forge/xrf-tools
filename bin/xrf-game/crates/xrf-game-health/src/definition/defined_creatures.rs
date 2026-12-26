use serde::Serialize;
use xrf_collections::BTreeMap;

use crate::definition::defined_creature::DefinedCreature;

/// Creatures of a game by section, with the definitions that weigh their hits.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(transparent)]
pub struct DefinedCreatures {
  creatures: BTreeMap<String, DefinedCreature>,
}

impl DefinedCreatures {
  /// Creates a table of `creatures` by section.
  pub fn new(creatures: impl IntoIterator<Item = (String, DefinedCreature)>) -> Self {
    Self {
      creatures: creatures.into_iter().collect(),
    }
  }

  /// Returns the creature of `section`, or `None` for a section that is no creature's. Hits on such an object are
  /// dropped.
  pub fn get(&self, section: &str) -> Option<&DefinedCreature> {
    self.creatures.get(section)
  }

  pub fn len(&self) -> usize {
    self.creatures.len()
  }

  pub fn is_empty(&self) -> bool {
    self.creatures.is_empty()
  }
}

use serde::Serialize;
use xrf_collections::BTreeMap;

use crate::definition::defined_creature::DefinedCreature;

/// What weighs the hits of every creature a game knows, by the section objects made of it name.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(transparent)]
pub struct DefinedCreatures {
  creatures: BTreeMap<String, DefinedCreature>,
}

impl DefinedCreatures {
  /// A table of `creatures` by section.
  pub fn new(creatures: impl IntoIterator<Item = (String, DefinedCreature)>) -> Self {
    Self {
      creatures: creatures.into_iter().collect(),
    }
  }

  /// The creature of `section`; `None` for a section that makes none, whose hits are dropped.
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

use std::sync::Arc;

use serde::Serialize;
use xrf_collections::BTreeMap;

use crate::perception::creature_perception_definition::CreaturePerceptionDefinition;

/// What each creature of a game notices and remembers, by the section objects made of it name.
#[derive(Clone, Debug, Default, Serialize)]
pub struct PerceptionDefinitions {
  creatures: BTreeMap<String, Arc<CreaturePerceptionDefinition>>,
}

impl PerceptionDefinitions {
  /// A table of `creatures` by section.
  pub fn new(creatures: impl IntoIterator<Item = (String, Arc<CreaturePerceptionDefinition>)>) -> Self {
    Self {
      creatures: creatures.into_iter().collect(),
    }
  }

  /// Returns what a creature of `section` notices and remembers; `None` for one that notices nothing.
  pub fn get(&self, section: &str) -> Option<&CreaturePerceptionDefinition> {
    self.creatures.get(section).map(Arc::as_ref)
  }

  pub fn len(&self) -> usize {
    self.creatures.len()
  }

  pub fn is_empty(&self) -> bool {
    self.creatures.is_empty()
  }
}

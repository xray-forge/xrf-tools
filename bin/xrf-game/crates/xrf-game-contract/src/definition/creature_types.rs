use serde::Serialize;
use xrf_collections::HashMap;
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::definition::creature_type::CreatureType;

/// Type of every creature the tree defines, by section, read once at a game's start and shared by its systems.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub struct CreatureTypes {
  sections: HashMap<String, CreatureType>,
}

impl CreatureTypes {
  /// Creates a table of `types` by section.
  pub fn new(types: impl IntoIterator<Item = (String, CreatureType)>) -> Self {
    Self {
      sections: types.into_iter().collect(),
    }
  }

  /// Returns the type of creatures of `section`, or `None` for a section that is no creature's.
  pub fn get(&self, section: &str) -> Option<CreatureType> {
    self.sections.get(section).copied()
  }

  /// Returns the type of object `id`, or `None` for one that does not exist or is no creature.
  pub fn find(&self, objects: &ObjectRegistry, id: ObjectId) -> Option<CreatureType> {
    self.get(&objects.get_records().get(id)?.section)
  }

  pub fn len(&self) -> usize {
    self.sections.len()
  }

  pub fn is_empty(&self) -> bool {
    self.sections.is_empty()
  }
}

use serde::Serialize;
use xrf_collections::HashMap;

use crate::definition::item_type::ItemType;

/// Type of every item the tree defines, by section, for the systems that ask nothing else of an item.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub struct ItemTypes {
  sections: HashMap<String, ItemType>,
}

impl ItemTypes {
  /// Creates a table of `types` by section.
  pub fn new(types: impl IntoIterator<Item = (String, ItemType)>) -> Self {
    Self {
      sections: types.into_iter().collect(),
    }
  }

  /// Returns the type of items of `section`, or `None` for a section that is no item's.
  pub fn get(&self, section: &str) -> Option<ItemType> {
    self.sections.get(section).copied()
  }
}

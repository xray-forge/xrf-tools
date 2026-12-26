use xrf_collections::BTreeMap;

use crate::creature::shared_definition::SharedDefinition;

/// A definition and the creatures that share it.
#[derive(Clone, Debug)]
pub(crate) struct SharedGroup {
  pub(crate) definition: SharedDefinition,
  /// The name of its first creature.
  pub(crate) first: String,
  /// How many creatures have it.
  pub(crate) creatures: usize,
  /// How many of them would have it take each name.
  pub(crate) names: BTreeMap<String, usize>,
}

impl SharedGroup {
  /// Returns the name most of its creatures would have it take, the first of equals; `None` where none has a word.
  pub(crate) fn get_shared_name(&self) -> Option<&str> {
    self
      .names
      .iter()
      .rev()
      .max_by_key(|(_, creatures)| **creatures)
      .map(|(name, _)| name.as_str())
  }
}

use xrf_collections::BTreeMap;
use xrf_game_definition::WrittenDefinition;

/// Definition with the creatures that share it.
#[derive(Clone, Debug)]
pub(crate) struct SharedGroup {
  pub(crate) definition: WrittenDefinition,
  /// Name of its first creature.
  pub(crate) first: String,
  /// Number of creatures that share it.
  pub(crate) creatures: usize,
  /// Number of creatures that prefer each name.
  pub(crate) names: BTreeMap<String, usize>,
}

impl SharedGroup {
  /// Returns the name most of its creatures prefer, the first in order among equals; `None` when none prefers one.
  pub(crate) fn get_shared_name(&self) -> Option<&str> {
    self
      .names
      .iter()
      .rev()
      .max_by_key(|(_, creatures)| **creatures)
      .map(|(name, _)| name.as_str())
  }
}

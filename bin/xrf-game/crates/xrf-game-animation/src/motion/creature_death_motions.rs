use std::sync::Arc;

use serde::Serialize;
use xrf_collections::BTreeMap;

/// Death motions of each creature section (`random_death_animations`), read once at a game's start and shared.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct CreatureDeathMotions {
  sections: BTreeMap<String, Vec<Arc<str>>>,
}

impl CreatureDeathMotions {
  /// Key of a section's death motions, read by X-Ray's `death_anims::setup`.
  pub const RANDOM_KEY: &'static str = "random_death_animations";

  /// Creates the table from the sections that name at least one motion.
  pub fn new(sections: BTreeMap<String, Vec<Arc<str>>>) -> Self {
    Self { sections }
  }

  /// Returns the death motions of creature section `section`. The list is empty for a section that names none.
  pub fn get(&self, section: &str) -> &[Arc<str>] {
    self.sections.get(section).map_or(&[], Vec::as_slice)
  }

  /// Returns the number of sections with death motions.
  pub fn len(&self) -> usize {
    self.sections.len()
  }

  pub fn is_empty(&self) -> bool {
    self.sections.is_empty()
  }
}

use std::sync::Arc;

use serde::Serialize;
use xrf_collections::BTreeMap;

/// The death motions each creature section draws from (`random_death_animations`), read once as a game starts and
/// shared.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct CreatureDeathMotions {
  sections: BTreeMap<String, Vec<Arc<str>>>,
}

impl CreatureDeathMotions {
  /// Key naming a section's death motions, `death_anims::setup`'s `random_death_animations`.
  pub const RANDOM_KEY: &'static str = "random_death_animations";

  /// Creates the table from each section naming one or more motions.
  pub fn new(sections: BTreeMap<String, Vec<Arc<str>>>) -> Self {
    Self { sections }
  }

  /// Returns the motions creature section `section` draws a death from; empty for one naming none.
  pub fn get(&self, section: &str) -> &[Arc<str>] {
    self.sections.get(section).map_or(&[], Vec::as_slice)
  }

  /// Returns how many sections name death motions.
  pub fn len(&self) -> usize {
    self.sections.len()
  }

  pub fn is_empty(&self) -> bool {
    self.sections.is_empty()
  }
}

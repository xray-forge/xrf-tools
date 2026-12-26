use serde::Serialize;
use xrf_collections::BTreeMap;

use crate::gait::creature_gait::CreatureGait;

/// Gait of every creature section that walks, read once at a game's start and shared.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(transparent)]
pub struct CreatureGaits {
  sections: BTreeMap<String, CreatureGait>,
}

impl CreatureGaits {
  pub fn new(sections: BTreeMap<String, CreatureGait>) -> Self {
    Self { sections }
  }

  /// Returns the gait of creature section `section`, or `None` for one that does not walk.
  pub fn get(&self, section: &str) -> Option<&CreatureGait> {
    self.sections.get(section)
  }
}

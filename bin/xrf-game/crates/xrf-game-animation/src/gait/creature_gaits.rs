use serde::Serialize;
use xrf_collections::BTreeMap;

use crate::gait::creature_gait::CreatureGait;

/// The gait of every creature section that walks, read once as a game starts and shared.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(transparent)]
pub struct CreatureGaits {
  sections: BTreeMap<String, CreatureGait>,
}

impl CreatureGaits {
  pub fn new(sections: BTreeMap<String, CreatureGait>) -> Self {
    Self { sections }
  }

  /// Returns the gait of creature section `section`; `None` for one that does not walk.
  pub fn get(&self, section: &str) -> Option<&CreatureGait> {
    self.sections.get(section)
  }
}

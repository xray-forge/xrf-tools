use serde::Serialize;
use xrf_collections::BTreeMap;

use crate::hud::hud_motion::HudMotion;

/// Motion variants of a hud by alias, resolved against the hands. A play draws one of them.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(transparent)]
pub struct HudMotions {
  motions: BTreeMap<String, Vec<HudMotion>>,
}

impl HudMotions {
  pub fn new(motions: BTreeMap<String, Vec<HudMotion>>) -> Self {
    Self { motions }
  }

  /// Returns whether the hud has `alias`, X-Ray's `HudAnimationExist`.
  pub fn has(&self, alias: &str) -> bool {
    self.motions.contains_key(alias)
  }

  /// Returns the variants of `alias`. The list is empty for an unknown alias, or one whose motions the hands lack.
  pub fn get_variants(&self, alias: &str) -> &[HudMotion] {
    self.motions.get(alias).map_or(&[], Vec::as_slice)
  }

  /// Returns variant `index` of `alias`.
  pub fn get(&self, alias: &str, index: u8) -> Option<&HudMotion> {
    self.get_variants(alias).get(usize::from(index))
  }

  pub fn len(&self) -> usize {
    self.motions.len()
  }

  pub fn is_empty(&self) -> bool {
    self.motions.is_empty()
  }
}

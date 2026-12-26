use serde::Serialize;
use xrf_collections::BTreeMap;

use crate::hud::hud_motion::HudMotion;

/// A hud's motions by alias, resolved against the hands, each with the variants a play draws one of.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(transparent)]
pub struct HudMotions {
  motions: BTreeMap<String, Vec<HudMotion>>,
}

impl HudMotions {
  pub fn new(motions: BTreeMap<String, Vec<HudMotion>>) -> Self {
    Self { motions }
  }

  /// Whether the section names `alias`, `HudAnimationExist`.
  pub fn has(&self, alias: &str) -> bool {
    self.motions.contains_key(alias)
  }

  /// The variants of `alias`; empty for one the section does not name or whose motions the hands lack.
  pub fn get_variants(&self, alias: &str) -> &[HudMotion] {
    self.motions.get(alias).map_or(&[], Vec::as_slice)
  }

  /// Variant `index` of `alias`, as a play drew it.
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

use serde::Serialize;
use xrf_game_definition::Definition;

use crate::definition::bone_hit_scale::BoneHitScale;
use crate::definition::bone_zone::BoneZone;

/// Effect of hits on each bone of a creature. xray16: `CDamageManager`.
#[derive(Clone, Debug, Default, Definition, PartialEq, Serialize)]
pub struct BoneHitScales {
  /// Effect on every bone without a zone.
  pub default: BoneHitScale,
  /// Zones over separate bones.
  pub zones: Vec<BoneZone>,
}

impl BoneHitScales {
  /// Returns the effect of a hit on `bone`. A bone without a zone, and a hit on no bone, use the default.
  pub fn get(&self, bone: Option<&str>) -> BoneHitScale {
    bone
      .and_then(|bone| {
        self
          .zones
          .iter()
          .find(|zone| zone.bones.iter().any(|covered| covered.eq_ignore_ascii_case(bone)))
      })
      .map_or(self.default, |zone| BoneHitScale {
        hit: zone.hit,
        wound: zone.wound,
      })
  }
}

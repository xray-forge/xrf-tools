use serde::Serialize;
use xrf_game_definition::Definition;

use crate::definition::bone_hit_scale::BoneHitScale;
use crate::definition::bone_zone::BoneZone;

/// How hits count on each bone of a creature. xray16: `CDamageManager`.
#[derive(Clone, Debug, Default, Definition, PartialEq, Serialize)]
pub struct BoneHitScales {
  /// On every bone no zone covers.
  pub default: BoneHitScale,
  /// The zones, each over bones of its own.
  pub zones: Vec<BoneZone>,
}

impl BoneHitScales {
  /// Returns how a hit on `bone` counts: as its zone says, else as the default, which a hit on no bone takes too.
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

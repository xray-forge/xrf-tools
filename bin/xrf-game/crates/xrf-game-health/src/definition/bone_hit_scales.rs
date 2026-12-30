use serde::Serialize;
use xrf_game_definition::Definition;

use crate::definition::bone_hit_scale::BoneHitScale;
use crate::definition::bone_scale_group::BoneScaleGroup;

/// Effect of hits on each bone of a creature. xray16: `CDamageManager`.
#[derive(Clone, Debug, Default, Definition, PartialEq, Serialize)]
pub struct BoneHitScales {
  /// Effect on every bone outside the groups.
  pub default: BoneHitScale,
  /// Groups of separate bones, each with an effect of its own.
  pub groups: Vec<BoneScaleGroup>,
}

impl BoneHitScales {
  /// Returns the effect of a hit on `bone`. A bone outside the groups, and a hit on no bone, use the
  /// default.
  pub fn get(&self, bone: Option<&str>) -> BoneHitScale {
    bone
      .and_then(|bone| {
        self
          .groups
          .iter()
          .find(|group| group.bones.iter().any(|covered| covered.eq_ignore_ascii_case(bone)))
      })
      .map_or(self.default, |group| BoneHitScale {
        hit: group.hit,
        wound: group.wound,
      })
  }
}

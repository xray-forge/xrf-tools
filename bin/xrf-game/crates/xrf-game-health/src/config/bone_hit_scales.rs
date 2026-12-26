use serde::Serialize;
use xrf_collections::HashMap;
use xrf_game_config::ConfigReader;

use crate::config::bone_hit_scale::BoneHitScale;

/// How hits count on each bone of a creature, a `damage` section as `CDamageManager::reload` reads it: every bone at
/// the `default` line's scales, the bones it names at their own.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct BoneHitScales {
  default: BoneHitScale,
  /// By bone name in lower case, as X-Ray names bones.
  bones: HashMap<String, BoneHitScale>,
}

impl BoneHitScales {
  /// The line every bone the section does not name takes.
  const DEFAULT_KEY: &'static str = "default";

  /// Reads a `damage` section; a missing `default` line counts other bones whole.
  pub fn read(section: &ConfigReader<'_, '_>) -> Self {
    let mut scales: Self = Self::default();

    for key in section.get_keys() {
      let Some(value) = section.get_text(key) else {
        continue;
      };
      let scale: BoneHitScale = BoneHitScale::parse(value);

      if key.eq_ignore_ascii_case(Self::DEFAULT_KEY) {
        scales.default = scale;
      } else {
        scales.bones.insert(key.to_ascii_lowercase(), scale);
      }
    }

    scales
  }

  /// Returns how a hit on `bone` counts (`CDamageManager::HitScale`): its own scales, else the default's, which a hit
  /// on no bone takes too.
  pub fn get(&self, bone: Option<&str>) -> BoneHitScale {
    bone
      .and_then(|bone| self.bones.get(&bone.to_ascii_lowercase()))
      .copied()
      .unwrap_or(self.default)
  }
}

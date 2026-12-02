use xrf_visual::LightsDescription;

use crate::parts::LevelTextureReference;

/// Level lights with their resolved spot projectors.
pub struct PackedLevelLights {
  pub lights: LightsDescription,
  pub projectors: Vec<LevelTextureReference>,
}

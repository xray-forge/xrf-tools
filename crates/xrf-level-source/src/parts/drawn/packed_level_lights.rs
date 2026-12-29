use xrf_visual::LightDescription;

use crate::parts::LevelTextureReference;

/// Level lights with their resolved spot projectors.
pub struct PackedLevelLights {
  pub lights: Vec<LightDescription>,
  pub projectors: Vec<LevelTextureReference>,
}

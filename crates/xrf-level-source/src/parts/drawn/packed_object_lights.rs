use xrf_visual::LightDescription;

use crate::parts::LevelTextureReference;

/// Lights of objects with their resolved spot projectors.
pub struct PackedObjectLights {
  /// Lights that each object gives, in its own space, in the order they were asked for.
  pub lights: Vec<Vec<LightDescription>>,
  pub projectors: Vec<LevelTextureReference>,
}

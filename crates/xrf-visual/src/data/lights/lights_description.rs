use crate::data::lights::light_animator_description::LightAnimatorDescription;
use crate::data::lights::light_description::LightDescription;

/// Lights of a level with the colour animations and projectors they use.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LightsDescription {
  pub lights: Vec<LightDescription>,
  pub animators: Vec<LightAnimatorDescription>,
  /// Projector textures of the spots, as the lamps name them.
  pub projectors: Vec<String>,
}

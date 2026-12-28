use crate::feature::lighting::lights::lights_feature::LightsFeature;
use crate::feature::lighting::shadows::atlas::light_shadow_atlas::LightShadowAtlas;

/// Inputs of the volumetric lighting from the lights: the view's lights, and the shadow atlas they scatter through.
#[derive(Clone, Copy)]
pub(crate) struct ShaftInputs<'a> {
  pub lights: &'a LightsFeature,
  pub atlas: LightShadowAtlas<'a>,
}

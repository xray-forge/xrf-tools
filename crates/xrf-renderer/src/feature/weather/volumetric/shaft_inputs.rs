use crate::feature::lighting::lights::lights_feature::LightsFeature;
use crate::feature::lighting::shadows::atlas::light_shadow_atlas::LightShadowAtlas;

/// Inputs of the light shafts from the lighting: the view's lights, and the shadow atlas that their volumes march
/// through.
#[derive(Clone, Copy)]
pub(crate) struct ShaftInputs<'a> {
  pub lights: &'a LightsFeature,
  pub atlas: LightShadowAtlas<'a>,
}

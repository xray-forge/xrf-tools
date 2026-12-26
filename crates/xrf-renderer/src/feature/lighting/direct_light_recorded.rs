use xrf_renderer_core::{GraphTexture, UniformBinding};

use crate::feature::lighting::contact_shadows::contact_shadow_uniform::ContactShadowUniform;

/// Results of the sun's light: the share of the sun reaching each pixel, and the settings of the lights' contact
/// shadows.
#[derive(Clone, Copy)]
pub(crate) struct DirectLightRecorded {
  pub sun_seen: GraphTexture,
  pub contact: UniformBinding<ContactShadowUniform>,
  /// Most lights each texel marches contact shadows towards; zero when the lights march none.
  pub contact_lights: u32,
}

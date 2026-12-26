use xrf_renderer_core::{GraphTexture, UniformBinding};

use crate::feature::lighting::contact_shadows::contact_shadow_uniform::ContactShadowUniform;

/// Results of the contact shadows: the sun's target, or a lit texel when none are marched, and the uniform the lights
/// march theirs by.
#[derive(Clone, Copy)]
pub(crate) struct ContactShadowsRecorded {
  pub sun: GraphTexture,
  pub uniform: UniformBinding<ContactShadowUniform>,
}

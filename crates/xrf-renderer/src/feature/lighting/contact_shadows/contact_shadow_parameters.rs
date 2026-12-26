use xrf_renderer_core::{GraphTexture, PassParameters, UniformBinding};

use crate::feature::lighting::contact_shadows::contact_shadow_uniform::ContactShadowUniform;

/// Inputs of the contact shadows' march: the G-buffer's normals, marks and depth, and the settings.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct ContactShadowParameters {
  #[texture(d2, unfilterable)]
  pub normal_target: GraphTexture,
  #[texture(d2, unfilterable)]
  pub material_target: GraphTexture,
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
  #[uniform]
  pub contact: UniformBinding<ContactShadowUniform>,
}

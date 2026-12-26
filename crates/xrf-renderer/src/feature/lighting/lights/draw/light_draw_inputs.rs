use xrf_renderer_core::UniformBinding;

use crate::feature::lighting::contact_shadows::contact_shadow_uniform::ContactShadowUniform;
use crate::feature::lighting::lights::draw::light_buffers::LightBuffers;
use crate::feature::lighting::shadows::atlas::light_shadow_atlas::LightShadowAtlas;
use crate::feature::tracing::view_tlas::traced_scene::TracedScene;
use crate::feature::weather::wet::wet_targets::WetTargets;

/// Inputs of the lights' draw beside the view's record.
///
/// They are the shadow atlas, the binning's buffers, the wetting's targets, the contact shadows' settings with the
/// lights marched per texel, and the scene's trace where the shadowed lights are traced, its rays turned by
/// `noise_frame`.
#[derive(Clone, Copy)]
pub(crate) struct LightDrawInputs<'a> {
  pub atlas: LightShadowAtlas<'a>,
  pub buffers: LightBuffers,
  pub wet: WetTargets,
  pub contact: UniformBinding<ContactShadowUniform>,
  pub contact_lights: u32,
  pub traced: Option<TracedScene<'a>>,
  pub noise_frame: u32,
}

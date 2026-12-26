use xrf_renderer_core::{GraphTexture, PassParameters, UniformBinding};

use crate::feature::lighting::lights::tracing::light_trace_uniform::LightTraceUniform;

/// Bindings of the lamps' traced visibility pass: its settings, and the visibility target, one light's share per slot
/// and four slots a layer.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 2)]
pub(crate) struct LightTracingParameters {
  #[uniform]
  pub light_trace: UniformBinding<LightTraceUniform>,
  #[storage_texture(d2_array, rgba8unorm, write)]
  pub light_visibility_out: GraphTexture,
}

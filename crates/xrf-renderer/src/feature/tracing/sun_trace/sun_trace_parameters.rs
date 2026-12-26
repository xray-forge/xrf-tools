use xrf_renderer_core::{GraphTexture, PassParameters, UniformBinding};

use crate::feature::tracing::sun_trace::sun_trace_uniform::SunTraceUniform;

/// Bindings of the traced sun shadow: the G-buffer's normals, material and depth, and the uniform.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct SunTraceParameters {
  #[texture(d2, unfilterable)]
  pub normal_target: GraphTexture,
  #[texture(d2, unfilterable)]
  pub material_target: GraphTexture,
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
  #[uniform]
  pub sun_trace: UniformBinding<SunTraceUniform>,
}

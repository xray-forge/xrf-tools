use crate::feature::lighting::lights::tracing::light_tracing_parameters::LightTracingParameters;
use crate::feature::tracing::view_tlas::trace_parameters::TraceParameters;

/// Bindings of the lights' traced visibility beside the lights' own: its targets, the level's geometry and the texture
/// cache's group.
#[derive(Clone, Copy)]
pub(crate) struct LightTraceBindings<'a> {
  pub tracing: &'a LightTracingParameters,
  pub trace: &'a TraceParameters<'a>,
  pub textures: &'a wgpu::BindGroup,
}

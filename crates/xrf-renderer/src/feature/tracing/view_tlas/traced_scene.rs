use crate::feature::tracing::view_tlas::trace_parameters::TraceParameters;

/// Level's geometry for a frame's rays: the trace's parameters, shared by every consumer, and the texture cache's
/// group.
#[derive(Clone, Copy)]
pub(crate) struct TracedScene<'a> {
  pub trace: TraceParameters<'a>,
  pub textures: &'a wgpu::BindGroup,
}

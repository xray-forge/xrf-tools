use crate::feature::tracing::scene_trace::reflection_scene_parameters::ReflectionSceneParameters;
use crate::feature::tracing::view_tlas::trace_parameters::TraceParameters;
use crate::feature::weather::sky::sky_parameters::SkyParameters;
use crate::pass::view::view_binding::ViewBinding;

/// Bindings of the scene pass for one list of rays: the view, the pass's parameters, the sky for rays that miss, the
/// level's geometry, and the texture cache's group.
#[derive(Clone, Copy)]
pub(crate) struct SceneTraceBindings<'a> {
  pub view: &'a ViewBinding,
  pub parameters: ReflectionSceneParameters<'a>,
  pub sky: SkyParameters<'a>,
  pub trace: TraceParameters<'a>,
  pub textures: &'a wgpu::BindGroup,
}

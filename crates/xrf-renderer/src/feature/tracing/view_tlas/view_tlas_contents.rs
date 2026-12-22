use xrf_math::glam::Vec3;

use crate::feature::scene::drawable::drawable_trace_instance::DrawableTraceInstance;
use crate::scene::static_scene::trace::static_trace::StaticTrace;

/// What a view's top level holds this frame.
#[derive(Clone, Copy)]
pub(crate) struct ViewTlasContents<'a> {
  /// The scene's trace, whose instances it holds every one of.
  pub trace: &'a StaticTrace,
  /// Where the view stands, which the trees it sways are the nearest to.
  pub camera: Vec3,
  /// The view's wind, nought while its trees stand still.
  pub sway_amplitude: f32,
  /// The drawable kinds' instances, such as grass cards and movable objects.
  pub kinds: &'a [DrawableTraceInstance<'a>],
}

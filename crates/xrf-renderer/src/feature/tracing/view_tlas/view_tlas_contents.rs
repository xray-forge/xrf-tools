use xrf_math::glam::Vec3;

use crate::scene::static_scene::trace::drawable_trace_instance::DrawableTraceInstance;
use crate::scene::static_scene::trace::static_trace::StaticTrace;

/// Contents of a view's top level this frame.
#[derive(Clone, Copy)]
pub(crate) struct ViewTlasContents<'a> {
  /// Trace of the scene, whose instances are all included.
  pub trace: &'a StaticTrace,
  /// Position of the view, which sways the trees nearest to it.
  pub camera: Vec3,
  /// Amplitude of the view's wind, zero while its trees stand still.
  pub sway_amplitude: f32,
  /// Instances of the drawable kinds, such as grass cards and movable objects.
  pub kinds: &'a [DrawableTraceInstance<'a>],
}

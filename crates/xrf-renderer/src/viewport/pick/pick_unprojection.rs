use xrf_math::glam::Vec2;
use xrf_renderer_contract::CameraView;

/// Data to unproject a pick's depth: its camera view and its point on the screen in normalised device coordinates.
#[derive(Clone, Copy)]
pub(crate) struct PickUnprojection {
  pub view: CameraView,
  pub ndc: Vec2,
}

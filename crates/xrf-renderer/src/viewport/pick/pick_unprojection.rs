use xrf_math::glam::Vec2;
use xrf_renderer_contract::CameraView;

/// How a pick's depth unprojects: the camera it looked through, which its depth is measured along, and its point on the
/// screen in normalised coordinates.
#[derive(Clone, Copy)]
pub(crate) struct PickUnprojection {
  pub view: CameraView,
  pub ndc: Vec2,
}

use xrf_renderer_contract::{CameraView, RenderCameraSettings};

/// Inputs of a frame's camera effects: the settings and the camera view.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CameraFrame {
  pub settings: RenderCameraSettings,
  pub view: CameraView,
}

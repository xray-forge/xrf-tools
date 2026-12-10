use xrf_renderer_contract::{CameraView, RenderCameraSettings};

/// What the camera draws a frame with: its settings and the view it looks through.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CameraFrame {
  pub settings: RenderCameraSettings,
  pub view: CameraView,
}

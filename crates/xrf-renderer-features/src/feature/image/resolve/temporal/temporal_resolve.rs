use xrf_math::glam::Mat4;
use xrf_renderer_scene::{FrameTexture, History};

use crate::feature::image::resolve::temporal::temporal_uniform::TemporalUniform;

/// State of TAA: the colour and distance history with each pixel's flicker, the drawn size `render` it was created for,
/// the last frame's unjittered view projection and view, and this frame's uniform.
pub(crate) struct TemporalResolve {
  pub history: History<FrameTexture>,
  pub flicker: History<FrameTexture>,
  pub render: (u32, u32),
  pub previous: Option<(Mat4, Mat4)>,
  pub uniform: TemporalUniform,
}

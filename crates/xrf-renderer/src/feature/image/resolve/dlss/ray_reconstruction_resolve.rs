use xrf_dlss::DlssRayReconstructor;
use xrf_math::glam::Mat4;

use crate::feature::image::resolve::dlss::ngx_evaluation::NgxEvaluation;
use crate::frame::targets::frame_texture::FrameTexture;

/// DLSS ray reconstruction of a view with its output.
pub(crate) struct RayReconstructionResolve {
  pub reconstructor: DlssRayReconstructor,
  /// Output frame at the resolved size.
  pub output: FrameTexture,
  /// Whether the next frame discards the history.
  pub is_reset: bool,
  /// This frame's unjittered view and projection, by which hit distances are placed.
  pub view: Mat4,
  pub projection: Mat4,
  pub evaluation: NgxEvaluation,
}

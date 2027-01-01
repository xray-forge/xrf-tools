use xrf_math::glam::Mat4;

use crate::feature::image::resolve::fsr::fsr_uniform::FsrUniform;
use crate::feature::image::resolve::fsr::targets::fsr_targets::FsrTargets;

/// State of an FSR resolve of one view.
pub(crate) struct FsrResolve {
  pub targets: FsrTargets,
  /// Constants of this frame.
  pub uniform: FsrUniform,
  /// View matrix of the last frame; `None` before the first.
  pub previous_view: Option<Mat4>,
}

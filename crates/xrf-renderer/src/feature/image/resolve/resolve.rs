use crate::feature::image::resolve::dlss::dlss_resolve::DlssResolve;
use crate::feature::image::resolve::dlss::ray_reconstruction_resolve::RayReconstructionResolve;
use crate::feature::image::resolve::fsr::fsr_uniform::FsrUniform;
use crate::feature::image::resolve::fsr::targets::fsr_targets::FsrTargets;
use crate::feature::image::resolve::temporal::temporal_resolve::TemporalResolve;

/// Temporal resolve of a view, with the state it keeps between frames.
pub(crate) enum Resolve {
  /// Temporal antialiasing.
  Temporal(Box<TemporalResolve>),
  /// FSR, with its targets and this frame's constants.
  Fsr {
    targets: Box<FsrTargets>,
    uniform: FsrUniform,
  },
  /// DLSS super resolution.
  Dlss(Box<DlssResolve>),
  /// DLSS ray reconstruction, which denoises and upscales in one network from the frame's guides.
  RayReconstruction(Box<RayReconstructionResolve>),
}

impl Resolve {
  /// Drops the history, so the next frame is resolved on its own, as after a cut.
  pub(crate) fn reset(&mut self) {
    match self {
      Self::Temporal(temporal) => temporal.previous = None,
      Self::Fsr { targets, .. } => targets.frames.restart(),
      Self::Dlss(resolve) => resolve.is_reset = true,
      Self::RayReconstruction(resolve) => resolve.is_reset = true,
    }
  }

  /// Makes the written history the one the next frame reads.
  pub(crate) fn swap(&mut self) {
    match self {
      Self::Temporal(temporal) => {
        temporal.history.swap();
        temporal.flicker.swap();
      }
      Self::Fsr { targets, .. } => targets.frames.swap(),
      Self::Dlss(resolve) => resolve.is_reset = false,
      Self::RayReconstruction(resolve) => resolve.is_reset = false,
    }
  }
}

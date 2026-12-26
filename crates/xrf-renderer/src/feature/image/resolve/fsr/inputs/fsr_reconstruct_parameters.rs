use xrf_renderer_core::{GraphTexture, PassParameters, ShaderAtomicU32, StorageArrayMut, UniformBinding};

use crate::feature::image::resolve::fsr::fsr_uniform::FsrUniform;

/// Parameters of FSR's depth reconstruction: the drawn depth and motion, and the previous depth it scatters into.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 0)]
pub(crate) struct FsrReconstructParameters {
  #[uniform]
  pub fsr: UniformBinding<FsrUniform>,
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
  #[texture(d2, unfilterable)]
  pub motion_target: GraphTexture,
  #[storage]
  pub reconstructed: StorageArrayMut<ShaderAtomicU32>,
}

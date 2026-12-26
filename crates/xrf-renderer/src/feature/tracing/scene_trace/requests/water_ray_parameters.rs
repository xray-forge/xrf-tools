use xrf_renderer_core::{GraphTexture, PassParameters, ShaderAtomicU32, StorageArray, StorageArrayMut, UniformBinding};

use crate::feature::tracing::scene_trace::requests::water_rays_uniform::WaterRaysUniform;

/// The water's every-pixel rays for the scene pass (`cs_water_scene`): their records (`WaterRays`), their uniform, and
/// the nearest water's depth, from which their starts are read. Group 6; the list's group 5 stays empty.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 6)]
pub(crate) struct WaterRayParameters {
  #[storage]
  pub water_rays: StorageArray<u32>,
  #[uniform]
  pub water_rays_frame: UniformBinding<WaterRaysUniform>,
  #[texture(d2, depth)]
  pub water_depth: GraphTexture,
  /// Calibration of the trace's light to the screen's (`WaterRays::calibration`).
  #[storage]
  pub water_calibration: StorageArrayMut<ShaderAtomicU32>,
}

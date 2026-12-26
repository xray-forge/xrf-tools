use xrf_renderer_core::{PassParameters, UniformBinding};

use crate::feature::weather::water::water_uniform::WaterUniform;

/// Bindings of the water's depth pass besides the scene: the water's uniform, which lifts its waves.
#[derive(PassParameters)]
#[parameters(group = 3)]
pub(crate) struct WaterDepthParameters {
  #[binding(1)]
  #[uniform]
  pub water: UniformBinding<WaterUniform>,
}

use xrf_renderer_core::{PassParameters, ShaderAtomicU32, StorageArray, StorageArrayMut, UniformBinding};

use crate::feature::lighting::lights::lights_uniform::LightsUniform;
use crate::feature::lighting::lights::records::light_record::LightRecord;

/// Bindings of the light binning: the lights' records, each cluster's count and lights, and the view's clusters.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 0)]
pub(crate) struct LightBinningParameters {
  #[storage]
  pub records: StorageArray<LightRecord>,
  #[storage]
  pub counts: StorageArrayMut<ShaderAtomicU32>,
  #[storage]
  pub items: StorageArrayMut<u32>,
  #[uniform]
  pub lights: UniformBinding<LightsUniform>,
}

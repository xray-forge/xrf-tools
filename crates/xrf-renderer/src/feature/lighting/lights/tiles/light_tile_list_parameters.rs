use xrf_renderer_core::{GraphTexture, PassParameters, ShaderAtomicU32, StorageArray, StorageArrayMut, UniformBinding};

use crate::feature::lighting::lights::lights_uniform::LightsUniform;

/// What the light tile list pass reads and writes: the frame's depth, each cluster's count of lights, and the list.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct LightTileListParameters {
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
  #[storage]
  pub counts: StorageArray<u32>,
  #[uniform]
  pub lights: UniformBinding<LightsUniform>,
  #[storage]
  pub light_tiles_out: StorageArrayMut<u32>,
  #[storage]
  pub light_tile_args_out: StorageArrayMut<ShaderAtomicU32>,
}

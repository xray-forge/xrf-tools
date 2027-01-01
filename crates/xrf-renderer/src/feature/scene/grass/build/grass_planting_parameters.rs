use xrf_math::glam::Vec4;
use xrf_renderer_contract::RenderGrassSlot;
use xrf_renderer_core::{
  PassParameters, ShaderAtomicU32, StorageArray, StorageArrayMut, StorageValue, StorageValueMut,
};

/// Bindings of the planting and the cull beside the ring (`GrassRingParameters`): the level's grid, slot records,
/// triangle bins, triangles and dither (`GrassLevel`), then the counts, cursors and one indexed draw a model, then the
/// view's lists (`GrassBuild`).
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct GrassPlantingParameters {
  #[storage]
  pub grid: StorageArray<u32>,
  #[storage]
  pub slots: StorageArray<RenderGrassSlot>,
  #[storage]
  pub bins: StorageArray<u32>,
  #[storage]
  pub triangles: StorageArray<f32>,
  #[storage]
  pub dither: StorageValue<[u32; 256]>,
  #[storage]
  pub counts: StorageArrayMut<ShaderAtomicU32>,
  #[storage]
  pub cursors: StorageArrayMut<ShaderAtomicU32>,
  #[storage]
  pub args: StorageArrayMut<u32>,
  #[storage]
  pub band_counts: StorageArrayMut<ShaderAtomicU32>,
  #[storage]
  pub schedule: StorageValueMut<[ShaderAtomicU32; 3]>,
  #[storage]
  pub planted: StorageArrayMut<Vec4>,
  #[storage]
  pub planted_models: StorageArrayMut<u32>,
  #[storage]
  pub sorted: StorageArrayMut<Vec4>,
}

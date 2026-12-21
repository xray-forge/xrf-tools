use xrf_math::glam::Vec4;
use xrf_renderer_core::{
  PassParameters, ShaderAtomicU32, StorageArray, StorageArrayMut, StorageValue, StorageValueMut,
};

/// What the planting and the cull read and write beside the ring (`GrassRingParameters`): the level's slot grid, its
/// planted slots' records, their triangle bins and the triangles, and the dither (`GrassLevel`); what each frame counts
/// into, the items planted a model then the frame's total, where each model's range goes on filling, and one indexed
/// draw a model; and the view's lists (`GrassBuild`), the stale cells a band counts and the schedule, the frame's items
/// as planted, each one's model and the same sorted by model.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct GrassPlantingParameters {
  #[storage]
  pub grid: StorageArray<u32>,
  #[storage]
  pub slot_records: StorageArray<u32>,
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

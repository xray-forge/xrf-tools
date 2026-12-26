use xrf_renderer_core::{GraphTexture, PassParameters, ShaderAtomicU32, StorageArrayMut};

/// Outputs of the reflections' trace under ray budgets, as a compute pass: each pixel's reflection with its ray's
/// length, the ray's end reason, and the denoiser's tile list with its indirect arguments (`DenoiserTileList`).
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 4)]
pub(crate) struct ReflectionTraceOutParameters {
  #[storage_texture(d2, rgba16float, write)]
  pub traced_out: GraphTexture,
  #[storage_texture(d2, r32float, write)]
  pub ends_out: GraphTexture,
  #[storage]
  pub denoiser_tiles_out: StorageArrayMut<u32>,
  #[storage]
  pub denoiser_tile_args: StorageArrayMut<ShaderAtomicU32>,
}

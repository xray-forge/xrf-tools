use xrf_renderer_core::{GraphTexture, PassParameters, ShaderAtomicU32, StorageArrayMut};

/// Where the reflections' trace writes under ray budgets, as a compute pass: what each pixel reflected and the ray's
/// length, and how its ray ended; and the tiles in which a pixel traces, listed for the denoiser's stages, and their
/// indirect draw's arguments, which count them (`DenoiserTileList`).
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

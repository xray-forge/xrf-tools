use xrf_renderer_core::{PassParameters, StorageArray};

/// Tiles a mask of the reflection denoiser draws, one entry per instance (`DenoiserTileList`, `common/denoiser_tiles`).
/// Group 5, past the trace's groups.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 5)]
pub(crate) struct DenoiserTileParameters {
  #[storage]
  pub denoiser_tiles: StorageArray<u32>,
}

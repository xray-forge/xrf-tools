use xrf_renderer_core::{PassParameters, StorageArray};

/// What the reflection denoiser's tile masks read beside the `ReflectionParameters` their sizes come from: the tiles
/// they mark, an entry an instance of their indirect draw (`DenoiserTileList`, `common/denoiser_tiles`). Group 5, past
/// the trace's groups.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 5)]
pub(crate) struct DenoiserTileParameters {
  #[storage]
  pub denoiser_tiles: StorageArray<u32>,
}

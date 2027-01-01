use xrf_renderer_core::{PassParameters, StorageArray};

/// The light tile list as the passes over it read it. Group 5, past every group they bind.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 5)]
pub(crate) struct LightTileParameters {
  #[storage]
  pub light_tiles: StorageArray<u32>,
  /// The arguments, whose instances count the tiles.
  #[storage]
  pub light_tile_args: StorageArray<u32>,
}

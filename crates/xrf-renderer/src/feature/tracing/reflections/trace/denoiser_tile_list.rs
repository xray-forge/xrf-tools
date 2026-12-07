use xrf_renderer_core::{
  FrameGraph, GraphBuffer, GraphBufferAccess, GraphBufferDescriptor, GraphDeclaration, StorageArray,
};

use crate::feature::tracing::reflections::draw::denoiser_tile_parameters::DenoiserTileParameters;
use crate::feature::tracing::reflections::draw::reflection_pass::ReflectionPass;

/// The tiles of traced pixels the reflection denoiser's stages shade in a frame (tile classification, as FidelityFX
/// SSSR's denoiser tile list), made in the frame's graph: each tile of `ReflectionPass::BUDGET_TILE` traced pixels a
/// side in which a pixel traces, listed by the budgeted trace's workgroup that takes it, and the indirect draw's
/// arguments that mark the denoiser's tile masks a quad an entry (`DenoiserTileMask`, `common/denoiser_tiles`). The
/// list is made on the GPU in the frame that draws by it, so nothing is read back and no frame draws by another
/// frame's tiles.
///
/// A texel no listed tile reaches keeps what its stage's target was cleared to, which is what the stage writes where
/// nothing is traced; a frame in which nothing traces marks no mask and shades no texel. A trace that lists no tiles
/// (the fragment trace) leaves the one entry `WHOLE`, which marks every mask whole.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DenoiserTileList {
  /// The entries, a tile's column in the low sixteen bits and its row in the high.
  pub tiles: GraphBuffer,
  /// The masks' draw's arguments (`wgpu::util::DrawIndirectArgs`), whose instances count the entries.
  pub args: GraphBuffer,
}

impl DenoiserTileList {
  /// The entry standing for the whole target (`DENOISER_TILE_WHOLE`).
  pub(crate) const WHOLE: u32 = u32::MAX;
  /// Vertices a tile's quad takes: two triangles.
  pub(crate) const QUAD_VERTICES: u32 = 6;
  /// What a list is reset from each frame: the draw's arguments for the tiles the budgeted trace lists, none yet, their
  /// instances the word it counts tiles into (`DENOISER_TILE_INSTANCES`); the same for the whole target, its one entry;
  /// then that entry.
  pub(crate) const RESET: [u32; 9] = [Self::QUAD_VERTICES, 0, 0, 0, Self::QUAD_VERTICES, 1, 0, 0, Self::WHOLE];
  const LISTED_ARGS_OFFSET: u64 = 0;
  const WHOLE_ARGS_OFFSET: u64 = 16;
  const WHOLE_ENTRY_OFFSET: u64 = 32;
  const ARGS_BYTES: u64 = size_of::<wgpu::util::DrawIndirectArgs>() as u64;

  /// A list for a trace of `traced` pixels, its entries' room `get_capacity`.
  pub(crate) fn new(graph: &mut FrameGraph<'_>, traced: (u32, u32)) -> Self {
    let entries: u64 = u64::from(Self::get_capacity(traced)) * size_of::<u32>() as u64;

    Self {
      tiles: graph.create_buffer(GraphBufferDescriptor::new("reflection denoiser tiles", entries)),
      args: graph.create_buffer(GraphBufferDescriptor::new(
        "reflection denoiser tile args",
        Self::ARGS_BYTES,
      )),
    }
  }

  /// The entries a trace of `traced` pixels lists at most: a tile each, as the budgeted trace takes a tile a workgroup,
  /// and the whole target's one at the least.
  pub(crate) fn get_capacity((width, height): (u32, u32)) -> u32 {
    let tile: u32 = ReflectionPass::BUDGET_TILE;

    (width.div_ceil(tile) * height.div_ceil(tile)).max(1)
  }

  /// What the masks bind to read the entries.
  pub(crate) fn to_read(self) -> DenoiserTileParameters {
    DenoiserTileParameters {
      denoiser_tiles: StorageArray::new(self.tiles),
    }
  }

  /// Empties the list for the budgeted trace to fill, copied from `reset` (`RESET`).
  pub(crate) fn add_clear<'a>(self, declaration: GraphDeclaration<'_, 'a>, reset: &'a wgpu::Buffer) {
    self.add_reset(declaration, reset, Self::LISTED_ARGS_OFFSET);
  }

  /// Lists the whole target as the one entry, copied from `reset` (`RESET`), for a trace that lists no tiles.
  pub(crate) fn add_whole<'a>(self, declaration: GraphDeclaration<'_, 'a>, reset: &'a wgpu::Buffer) {
    self.add_reset(declaration, reset, Self::WHOLE_ARGS_OFFSET);
  }

  /// Sets the draw's arguments to those at `args_offset` of `reset` and the first entry to the whole target's, which
  /// the trace overwrites with the first tile it lists.
  fn add_reset<'a>(
    self,
    GraphDeclaration { graph, bindings, .. }: GraphDeclaration<'_, 'a>,
    reset: &'a wgpu::Buffer,
    args_offset: u64,
  ) {
    let reset: GraphBuffer = bindings.import_buffer(graph, "reflection denoiser tile reset", reset);
    let Self { tiles, args } = self;

    graph
      .add_encoder_pass("reflection denoiser tiles")
      .buffer(reset, GraphBufferAccess::CopySource)
      .buffer(tiles, GraphBufferAccess::CopyDestination)
      .buffer(args, GraphBufferAccess::CopyDestination)
      .record(move |context| {
        let (reset, tiles, args) = (
          context.get_buffer(reset),
          context.get_buffer(tiles),
          context.get_buffer(args),
        );
        let encoder: &mut wgpu::CommandEncoder = context.get_encoder();

        encoder.copy_buffer_to_buffer(reset, args_offset, args, 0, Self::ARGS_BYTES);
        encoder.copy_buffer_to_buffer(reset, Self::WHOLE_ENTRY_OFFSET, tiles, 0, size_of::<u32>() as u64);
      });
  }
}

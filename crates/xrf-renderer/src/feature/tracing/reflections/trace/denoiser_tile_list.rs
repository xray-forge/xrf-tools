use xrf_renderer_core::{
  FrameGraph, GraphBuffer, GraphBufferAccess, GraphBufferDescriptor, GraphDeclaration, StorageArray,
};

use crate::feature::tracing::reflections::draw::denoiser_tile_parameters::DenoiserTileParameters;
use crate::feature::tracing::reflections::draw::reflection_pass::ReflectionPass;

/// Tiles in which a pixel traces, which the reflection denoiser's stages shade (tile classification, as in FidelityFX
/// SSSR's denoiser tile list).
///
/// A tile is `ReflectionPass::BUDGET_TILE` traced pixels a side. The workgroup of the budgeted trace that takes it
/// lists it, and an indirect draw marks the tile masks with a quad per entry (`DenoiserTileMask`,
/// `common/denoiser_tiles`). The list is written and read on the GPU in the same frame.
///
/// A texel no listed tile reaches keeps its target's clear value, which is what the stage writes where nothing is
/// traced. The fragment trace lists no tiles and leaves the one entry `WHOLE`, which marks every mask whole.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DenoiserTileList {
  /// Entries, each a tile's column in the low 16 bits and its row in the high.
  pub tiles: GraphBuffer,
  /// Arguments of the masks' draw (`wgpu::util::DrawIndirectArgs`), whose instances count the entries.
  pub args: GraphBuffer,
}

impl DenoiserTileList {
  /// Entry that stands for the whole target (`DENOISER_TILE_WHOLE`).
  pub(crate) const WHOLE: u32 = u32::MAX;
  /// Vertices of a tile's quad, two triangles.
  pub(crate) const QUAD_VERTICES: u32 = 6;
  /// Values a list is reset from each frame: the draw's arguments with no tile yet, whose instances the budgeted trace
  /// counts up (`DENOISER_TILE_INSTANCES`); the arguments for the whole target's one entry; then that entry.
  pub(crate) const RESET: [u32; 9] = [Self::QUAD_VERTICES, 0, 0, 0, Self::QUAD_VERTICES, 1, 0, 0, Self::WHOLE];
  const LISTED_ARGS_OFFSET: u64 = 0;
  const WHOLE_ARGS_OFFSET: u64 = 16;
  const WHOLE_ENTRY_OFFSET: u64 = 32;
  const ARGS_BYTES: u64 = size_of::<wgpu::util::DrawIndirectArgs>() as u64;

  /// Creates a list for a trace of `traced` pixels, with room for `get_capacity` entries.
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

  /// Returns the most entries a trace of `traced` pixels lists: one per tile, and at least the whole target's one.
  pub(crate) fn get_capacity((width, height): (u32, u32)) -> u32 {
    let tile: u32 = ReflectionPass::BUDGET_TILE;

    (width.div_ceil(tile) * height.div_ceil(tile)).max(1)
  }

  /// Returns the bindings by which the masks read the entries.
  pub(crate) fn to_read(self) -> DenoiserTileParameters {
    DenoiserTileParameters {
      denoiser_tiles: StorageArray::new(self.tiles),
    }
  }

  /// Empties the list for the budgeted trace to fill, from `reset` (`RESET`).
  pub(crate) fn add_clear<'a>(self, declaration: GraphDeclaration<'_, 'a>, reset: &'a wgpu::Buffer) {
    self.add_reset(declaration, reset, Self::LISTED_ARGS_OFFSET);
  }

  /// Lists the whole target as the one entry, from `reset` (`RESET`), for a trace that lists no tiles.
  pub(crate) fn add_whole<'a>(self, declaration: GraphDeclaration<'_, 'a>, reset: &'a wgpu::Buffer) {
    self.add_reset(declaration, reset, Self::WHOLE_ARGS_OFFSET);
  }

  /// Copies the draw's arguments at `args_offset` of `reset`, and the whole target's entry as the first, which the
  /// trace overwrites with its first tile.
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

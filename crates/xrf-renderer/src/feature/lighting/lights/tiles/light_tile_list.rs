use xrf_renderer_core::{
  FrameGraph, GraphBuffer, GraphBufferAccess, GraphBufferDescriptor, GraphDeclaration, StorageArray,
};

use crate::feature::lighting::lights::tiles::light_tile_parameters::LightTileParameters;
use crate::pass::build::screen_tiles::ScreenTiles;

/// The tiles of a frame its local lights may reach, listed on the GPU in the frame that draws by them (tile
/// classification). The contact shadows, the visibility and the lights run over these tiles alone, by one set of
/// indirect arguments: a draw of a quad a tile, a dispatch of a workgroup a tile, and one of a workgroup a quarter.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LightTileList {
  pub tiles: GraphBuffer,
  pub args: GraphBuffer,
}

impl LightTileList {
  /// Pixels a tile takes a side (`LIGHT_TILE`).
  pub(crate) const TILE: u32 = 16;
  /// Workgroups a row of a dispatch holds (`LIGHT_TILE_ROW`).
  pub(crate) const ROW: u32 = 256;
  /// Arguments of an empty list: the draw's four words, then three for each dispatch.
  pub(crate) const RESET: [u32; 10] = [ScreenTiles::QUAD_VERTICES, 0, 0, 0, Self::ROW, 0, 1, Self::ROW, 0, 4];
  /// Bytes the draw's arguments start at.
  pub(crate) const DRAW_OFFSET: u64 = 0;
  /// Bytes the arguments of the dispatch of a workgroup a tile start at.
  pub(crate) const DISPATCH_OFFSET: u64 = size_of::<wgpu::util::DrawIndirectArgs>() as u64;
  /// Bytes the arguments of the dispatch of a workgroup a quarter of a tile start at.
  pub(crate) const QUARTER_DISPATCH_OFFSET: u64 =
    Self::DISPATCH_OFFSET + size_of::<wgpu::util::DispatchIndirectArgs>() as u64;

  /// Creates the list of a frame of `size` pixels, with room for every tile.
  pub(crate) fn new(graph: &mut FrameGraph<'_>, size: (u32, u32)) -> Self {
    let entries: u32 = ScreenTiles::count(size, Self::TILE).max(1);

    Self {
      tiles: graph.create_buffer(GraphBufferDescriptor::new(
        "light tiles",
        u64::from(entries) * size_of::<u32>() as u64,
      )),
      args: graph.create_buffer(GraphBufferDescriptor::new(
        "light tile args",
        size_of_val(&Self::RESET) as u64,
      )),
    }
  }

  /// Empties the list for a frame, its arguments copied from `reset` (`RESET`).
  pub(crate) fn add_reset<'a>(
    self,
    GraphDeclaration { graph, bindings, .. }: GraphDeclaration<'_, 'a>,
    reset: &'a wgpu::Buffer,
  ) {
    let reset: GraphBuffer = bindings.import_buffer(&mut *graph, "light tile reset", reset);
    let Self { tiles, args } = self;

    // The first entry is cleared so the graph sees the list written before its pass, which may read what it binds.
    graph
      .add_encoder_pass("light tile reset")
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

        encoder.copy_buffer_to_buffer(reset, 0, args, 0, size_of_val(&Self::RESET) as u64);
        encoder.clear_buffer(tiles, 0, Some(size_of::<u32>() as u64));
      });
  }

  /// Returns what the passes over the tiles bind.
  pub(crate) fn to_read(self) -> LightTileParameters {
    LightTileParameters {
      light_tiles: StorageArray::new(self.tiles),
      light_tile_args: StorageArray::new(self.args),
    }
  }
}

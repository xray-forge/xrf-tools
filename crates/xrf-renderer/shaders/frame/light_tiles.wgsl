#import "common/screen_tiles"

// The tiles of the frame the local lights' passes run over (`LightTileList`), and the words of their indirect arguments
// `frame/light_tile_list` counts them into.

// Pixels a tile takes a side.
const LIGHT_TILE: u32 = 16u;
// Workgroups a row of an indirect dispatch holds, so no dimension passes a device's limit.
const LIGHT_TILE_ROW: u32 = 256u;
// The draw's instances, which count the tiles.
const LIGHT_TILE_COUNT: u32 = 1u;
// The rows of the dispatch of a workgroup a tile, and of the one of a workgroup a quarter of a tile.
const LIGHT_TILE_ROWS: u32 = 5u;
const LIGHT_TILE_QUARTER_ROWS: u32 = 8u;

// Returns the first pixel of a tile's `quarter` of four, itself half a tile a side.
fn light_tile_quarter(tile: vec2<u32>, quarter: u32) -> vec2<u32> {
  return (tile * 2u + vec2<u32>(quarter & 1u, quarter >> 1u)) * (LIGHT_TILE / 2u);
}

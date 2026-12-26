#import "common/camera"
#import "common/light_clusters"
#import "frame/light_tiles"
#import "generated/frame/light_tile_list"

// Lists the tiles of the frame a local light may reach (2.5D light culling), a workgroup a tile: first the slices any
// of its columns of clusters holds a light in, then whether a pixel drawn in it stands in one of those slices.

// Pixels past a tile's first corner that list it too. The visibility pass reads the half-size contact shadows one texel
// past its pixel's, which may stand in the next tile.
const LIGHT_TILE_APRON: i32 = 2;
// Pixels an invocation tests a side, five invocations covering a tile and its apron.
const LIGHT_TILE_BLOCK: u32 = 4u;

// A bit a slice in which a light reaches the tile's columns.
var<workgroup> lit_slices: atomic<u32>;
var<workgroup> reached: atomic<u32>;

fn get_column(pixel: vec2<i32>, size: vec2<i32>) -> vec2<u32> {
  return light_column((vec2<f32>(clamp(pixel, vec2<i32>(0), size - 1)) + 0.5) / vec2<f32>(size));
}

// An invocation a slice, of which there are no more than invocations.
fn note_slice(slice: u32, first: vec2<u32>, last: vec2<u32>) {
  for (var row: u32 = first.y; row <= last.y; row++) {
    for (var column: u32 = first.x; column <= last.x; column++) {
      if (counts[light_cluster_index(vec2<u32>(column, row), slice)] > 0u) {
        atomicOr(&lit_slices, 1u << slice);
        return;
      }
    }
  }
}

fn is_lit(pixel: vec2<i32>, size: vec2<i32>, slices: u32) -> bool {
  if (any(pixel < vec2<i32>(0)) || any(pixel >= size)) {
    return false;
  }

  let depth: f32 = textureLoad(depth_target, pixel, 0);

  if (depth <= 0.0) {
    return false;
  }

  let along: f32 = -camera_view_position(vec2<f32>(pixel) + 0.5, depth).z;

  return ((slices >> light_slice(lights, along)) & 1u) != 0u;
}

@compute @workgroup_size(5, 5)
fn cs_list_light_tiles(
  @builtin(workgroup_id) group: vec3<u32>,
  @builtin(local_invocation_id) local: vec3<u32>,
  @builtin(local_invocation_index) index: u32,
) {
  let size: vec2<i32> = vec2<i32>(camera.viewport.xy);
  let end: vec2<i32> = vec2<i32>((group.xy + 1u) * LIGHT_TILE);
  let origin: vec2<i32> = end - i32(LIGHT_TILE) - LIGHT_TILE_APRON;

  if (index < LIGHT_CLUSTERS_Z) {
    note_slice(index, get_column(origin, size), get_column(end - 1, size));
  }

  workgroupBarrier();

  let slices: u32 = atomicLoad(&lit_slices);

  if (slices != 0u) {
    let first: vec2<i32> = origin + vec2<i32>(local.xy * LIGHT_TILE_BLOCK);

    for (var texel: u32 = 0u; texel < LIGHT_TILE_BLOCK * LIGHT_TILE_BLOCK; texel++) {
      if (atomicLoad(&reached) != 0u) {
        break;
      }

      let pixel: vec2<i32> = first + vec2<i32>(vec2<u32>(texel % LIGHT_TILE_BLOCK, texel / LIGHT_TILE_BLOCK));

      if (all(pixel < end) && is_lit(pixel, size, slices)) {
        atomicStore(&reached, 1u);
      }
    }
  }

  workgroupBarrier();

  if (index == 0u && atomicLoad(&reached) != 0u) {
    let slot: u32 = atomicAdd(&light_tile_args_out[LIGHT_TILE_COUNT], 1u);

    light_tiles_out[slot] = screen_tile_entry(group.xy);

    if (slot % LIGHT_TILE_ROW == 0u) {
      atomicAdd(&light_tile_args_out[LIGHT_TILE_ROWS], 1u);
      atomicAdd(&light_tile_args_out[LIGHT_TILE_QUARTER_ROWS], 1u);
    }
  }
}

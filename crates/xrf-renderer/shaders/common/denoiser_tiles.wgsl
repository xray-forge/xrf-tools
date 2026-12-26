#import "common/fullscreen"

// Tile list of the reflection denoiser, classified as in FidelityFX SSSR.
//
// The budgeted trace lists each tile of `DENOISER_TILE` pixels a side in which a pixel traces, with its column in the
// low 16 bits and its row in the high, and counts it into the instances of an indirect draw. That draw writes a quad
// per entry into a depth mask at each size the stages draw at. Each stage's full-screen triangle is depth tested
// against its mask, so a texel no listed tile reaches keeps the cleared value, which is what its stage writes where
// nothing is traced. A trace without a list leaves the one entry `DENOISER_TILE_WHOLE`, which covers the whole target.

// Side of a tile in traced pixels, the same as the budgeted trace's workgroup.
const DENOISER_TILE: u32 = 16u;
// Traced pixels a side for each texel of the denoiser's average.
const DENOISER_AVERAGE_RATIO: u32 = 8u;
// Entry that stands for the whole target.
const DENOISER_TILE_WHOLE: u32 = 0xffffffffu;
// Word of the indirect draw's arguments that counts the listed tiles: the instance count.
const DENOISER_TILE_INSTANCES: u32 = 1u;
// Depth a listed tile's quad writes into a mask cleared to zero. The full-screen triangle's depth of zero passes a
// stage's test only before it.
const DENOISER_TILE_DEPTH: f32 = 0.5;

// Returns an entry's rect in a target of `size` texels, least corner then most, at `scale` texels a tile. It grows by
// `margin` texels towards the origin and is clamped to the target. `DENOISER_TILE_WHOLE` gives the whole target.
fn denoiser_tile_rect(entry: u32, size: vec2<f32>, scale: f32, margin: f32) -> vec4<f32> {
  if (entry == DENOISER_TILE_WHOLE) {
    return vec4<f32>(vec2<f32>(0.0), size);
  }

  let tile: vec2<f32> = vec2<f32>(f32(entry & 0xffffu), f32(entry >> 16u));

  return vec4<f32>(max(tile * scale - margin, vec2<f32>(0.0)), min((tile + 1.0) * scale, size));
}

// Returns an entry's rect in a target of the traced size: its tile's pixels.
fn traced_tile_rect(entry: u32, traced: vec2<u32>) -> vec4<f32> {
  return denoiser_tile_rect(entry, vec2<f32>(traced), f32(DENOISER_TILE), 0.0);
}

// Returns the size of the denoiser's average over a trace of `traced` pixels.
fn denoiser_average_size(traced: vec2<u32>) -> vec2<u32> {
  return (traced + DENOISER_AVERAGE_RATIO - 1u) / DENOISER_AVERAGE_RATIO;
}

// Returns an entry's rect in the average over a trace of `traced` pixels.
fn average_tile_rect(entry: u32, traced: vec2<u32>) -> vec4<f32> {
  return denoiser_tile_rect(entry, vec2<f32>(denoiser_average_size(traced)),
    f32(DENOISER_TILE / DENOISER_AVERAGE_RATIO), 0.0);
}

// Returns an entry's rect in a target of `frame` pixels, at `ratio` frame pixels a traced pixel: every frame pixel
// whose upscale reads one of the tile's traced pixels.
//
// With a ratio above one, a frame pixel reads the traced pixel it falls in and the next one each way, so the rect
// reaches one traced pixel further towards the origin.
fn frame_tile_rect(entry: u32, frame: vec2<u32>, ratio: f32) -> vec4<f32> {
  return denoiser_tile_rect(entry, vec2<f32>(frame), f32(DENOISER_TILE) * ratio, select(0.0, ratio, ratio > 1.0));
}

// Returns the corner of the unit square for a quad's `vertex` of six, in two triangles.
fn denoiser_tile_corner(vertex: u32) -> vec2<f32> {
  return vec2<f32>(f32((0x32u >> vertex) & 1u), f32((0x2cu >> vertex) & 1u));
}

// Returns `vertex` of six of a listed tile's quad over `rect` of a mask of `size` texels, in clip space at
// `DENOISER_TILE_DEPTH`.
fn denoiser_tile_vertex(vertex: u32, rect: vec4<f32>, size: vec2<f32>) -> FullscreenVarying {
  let texel: vec2<f32> = mix(rect.xy, rect.zw, denoiser_tile_corner(vertex));
  var out: FullscreenVarying;

  out.clip = vec4<f32>(texel.x / size.x * 2.0 - 1.0, 1.0 - texel.y / size.y * 2.0, DENOISER_TILE_DEPTH, 1.0);

  return out;
}

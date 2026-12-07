#import "common/fullscreen"

// The reflection denoiser's tile list (tile classification, as FidelityFX SSSR lists the tiles its denoiser runs over):
// the budgeted trace lists each tile of `DENOISER_TILE` traced pixels a side in which a pixel traces, its column in the
// low sixteen bits and its row in the high, counting it into the instances of an indirect draw, which draws a quad an
// entry over the texels its tile's pixels reach into a depth mask at each size the stages draw at. Each stage's
// full-screen triangle is depth tested against its size's mask, so a texel no listed tile reaches is never shaded and
// keeps what its target was cleared to, which is what its stage writes where nothing is traced. A trace that lists no
// tiles leaves the one entry `DENOISER_TILE_WHOLE`, and the stages draw over their whole targets.

// Traced pixels a tile takes a side: the budgeted trace's workgroup's.
const DENOISER_TILE: u32 = 16u;
// Traced pixels a side each texel of the denoiser's average stands for.
const DENOISER_AVERAGE_RATIO: u32 = 8u;
// The entry standing for the whole target.
const DENOISER_TILE_WHOLE: u32 = 0xffffffffu;
// The word of the indirect draw's arguments the tiles listed are counted into: its instances.
const DENOISER_TILE_INSTANCES: u32 = 1u;
// The depth a listed tile's quad writes into a mask cleared to none, past the full-screen triangle's none, which a
// stage's depth test passes only before it.
const DENOISER_TILE_DEPTH: f32 = 0.5;

// An entry's rect in a target `size` texels across, its least corner then its most: `scale` texels a tile a side,
// grown `margin` texels towards the target's origin and held to the target; the whole target for
// `DENOISER_TILE_WHOLE`.
fn denoiser_tile_rect(entry: u32, size: vec2<f32>, scale: f32, margin: f32) -> vec4<f32> {
  if (entry == DENOISER_TILE_WHOLE) {
    return vec4<f32>(vec2<f32>(0.0), size);
  }

  let tile: vec2<f32> = vec2<f32>(f32(entry & 0xffffu), f32(entry >> 16u));

  return vec4<f32>(max(tile * scale - margin, vec2<f32>(0.0)), min((tile + 1.0) * scale, size));
}

// An entry's rect in a target at the traced size `traced`: its tile's pixels.
fn traced_tile_rect(entry: u32, traced: vec2<u32>) -> vec4<f32> {
  return denoiser_tile_rect(entry, vec2<f32>(traced), f32(DENOISER_TILE), 0.0);
}

// The size of the denoiser's average over a trace of `traced` pixels.
fn denoiser_average_size(traced: vec2<u32>) -> vec2<u32> {
  return (traced + DENOISER_AVERAGE_RATIO - 1u) / DENOISER_AVERAGE_RATIO;
}

// An entry's rect in the average over a trace of `traced` pixels: the texels of its tile's blocks.
fn average_tile_rect(entry: u32, traced: vec2<u32>) -> vec4<f32> {
  return denoiser_tile_rect(entry, vec2<f32>(denoiser_average_size(traced)),
    f32(DENOISER_TILE / DENOISER_AVERAGE_RATIO), 0.0);
}

// An entry's rect in a target of `frame` pixels, `ratio` frame pixels a traced pixel each way: every frame pixel the
// upscale reads one of its tile's traced pixels for. Below the frame's size a frame pixel reads the traced pixel it
// falls in and the next one each way, so the rect reaches a traced pixel further towards the origin; at it, a pixel
// reads its own alone.
fn frame_tile_rect(entry: u32, frame: vec2<u32>, ratio: f32) -> vec4<f32> {
  return denoiser_tile_rect(entry, vec2<f32>(frame), f32(DENOISER_TILE) * ratio, select(0.0, ratio, ratio > 1.0));
}

// Where a quad's `vertex` of six stands in its rect, two triangles over it: a corner of the unit square.
fn denoiser_tile_corner(vertex: u32) -> vec2<f32> {
  return vec2<f32>(f32((0x32u >> vertex) & 1u), f32((0x2cu >> vertex) & 1u));
}

// A listed tile's quad as a mask takes it, an instance a tile: its `vertex` of six over `rect` of a mask `size` texels
// across, in clip space at the depth that lets a stage through.
fn denoiser_tile_vertex(vertex: u32, rect: vec4<f32>, size: vec2<f32>) -> FullscreenVarying {
  let texel: vec2<f32> = mix(rect.xy, rect.zw, denoiser_tile_corner(vertex));
  var out: FullscreenVarying;

  out.clip = vec4<f32>(texel.x / size.x * 2.0 - 1.0, 1.0 - texel.y / size.y * 2.0, DENOISER_TILE_DEPTH, 1.0);

  return out;
}

#import "common/fullscreen"

// Square tiles of a target as a list made on the GPU holds them: a tile an entry, its column in the low sixteen bits
// and its row in the high, drawn as a quad an instance.

fn screen_tile_entry(tile: vec2<u32>) -> u32 {
  return tile.x | (tile.y << 16u);
}

fn screen_tile(entry: u32) -> vec2<u32> {
  return vec2<u32>(entry & 0xffffu, entry >> 16u);
}

// Returns the corner of the unit square for a quad's `vertex` of six, in two triangles.
fn screen_tile_corner(vertex: u32) -> vec2<f32> {
  return vec2<f32>(f32((0x32u >> vertex) & 1u), f32((0x2cu >> vertex) & 1u));
}

// Returns `vertex` of six of a quad over `rect` of a target of `size` texels, least corner then most, at `depth`.
fn screen_tile_vertex(vertex: u32, rect: vec4<f32>, size: vec2<f32>, depth: f32) -> FullscreenVarying {
  let texel: vec2<f32> = mix(rect.xy, rect.zw, screen_tile_corner(vertex));
  var out: FullscreenVarying;

  out.clip = vec4<f32>(texel.x / size.x * 2.0 - 1.0, 1.0 - texel.y / size.y * 2.0, depth, 1.0);

  return out;
}

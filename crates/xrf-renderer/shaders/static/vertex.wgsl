// Static vertex as its layout's arena holds it (`StaticLayout`), eight words: the position as three floats, which an
// acceleration structure reads in place; the binormal, normal and tangent as `D3DCOLOR`s; the base coordinate; and a
// word of the layout's own. That last word is a sector's lightmap coordinate or its water's colour, a tree's rigidity,
// or the second float of a spawned model's coordinate.
const VERTEX_WORDS: u32 = 8u;
const VERTEX_POSITION: u32 = 0u;
const VERTEX_BINORMAL: u32 = 3u;
const VERTEX_NORMAL: u32 = 4u;
const VERTEX_TANGENT: u32 = 5u;
const VERTEX_UV: u32 = 6u;
const VERTEX_EXTRA: u32 = 7u;

// Unpacks two sign-extended shorts from a word, the low half first.
fn unpack_shorts(word: u32) -> vec2<f32> {
  return vec2<f32>(f32(bitcast<i32>(word << 16u) >> 16u), f32(bitcast<i32>(word) >> 16u));
}

// Unpacks a direction from a `D3DCOLOR`, whose blue, green and red bytes are z, y and x.
fn unpack_direction(packed: vec4<f32>) -> vec3<f32> {
  return packed.zyx * 2.0 - 1.0;
}

// Returns a sector's base coordinate: two shorts over 1024, with fractions in the fourth bytes of the tangent and
// binormal.
fn baked_uv(word: u32, tangent: vec4<f32>, binormal: vec4<f32>) -> vec2<f32> {
  return (unpack_shorts(word) + vec2<f32>(tangent.w, binormal.w)) / 1024.0;
}

// Returns a sector's lightmap coordinate: two shorts over 32768.
fn baked_lightmap_uv(word: u32) -> vec2<f32> {
  return unpack_shorts(word) / 32768.0;
}

// Returns a position from its three words.
fn vertex_position(x: u32, y: u32, z: u32) -> vec3<f32> {
  return vec3<f32>(bitcast<f32>(x), bitcast<f32>(y), bitcast<f32>(z));
}

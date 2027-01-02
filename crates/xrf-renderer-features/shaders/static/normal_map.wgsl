// Places of a surface's normal maps among the bits of its `gloss_normal_maps`; a terrain's layers take the first four.
const NORMAL_MAP_OWN: u32 = 0u;
const NORMAL_MAP_DETAIL: u32 = 1u;

// Returns whether the normal map at `place` is packed with its gloss, by its surface's `gloss_normal_maps`.
fn is_gloss_packed(gloss_normal_maps: u32, place: u32) -> bool {
  return (gloss_normal_maps & (1u << place)) != 0u;
}

// Returns the normal in a normal map's `texel`, half a unit long, in the space of a surface's tangent, binormal and
// normal. The binormal runs down the texture.
//
// A map packed with its gloss holds the gloss, Z, Y and X from red to alpha. Any other holds X and Y in red and green,
// with Y up the texture, and its Z is worked out.
fn unpack_normal(texel: vec4<f32>, is_packed: bool) -> vec3<f32> {
  if (is_packed) {
    return texel.wzy - 0.5;
  }

  let along: vec2<f32> = vec2<f32>(texel.x - 0.5, 0.5 - texel.y);

  return vec3<f32>(along, sqrt(max(0.25 - dot(along, along), 0.0)));
}

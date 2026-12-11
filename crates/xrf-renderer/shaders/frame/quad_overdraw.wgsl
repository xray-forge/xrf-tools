#import "common/fullscreen"

// The quad overdraw's debug view: how many triangles each 2 by 2 quad of pixels sees in the G-buffer, from the triangle
// each pixel shades (`static/triangle_ids`, `grass/triangle_ids`), written over the light target in red; nought where
// the pixel shows neither the static scene nor the grass. The G-buffer shades a quad once a triangle seen in it, all
// four lanes running for their derivatives whether their pixels are that triangle's or not.

#import "generated/frame/quad_overdraw"

@fragment
fn fs_quad_overdraw(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let texel: vec2<i32> = vec2<i32>(in.clip.xy);

  if (textureLoad(triangle_ids, texel, 0).x == 0u) {
    return vec4<f32>(0.0);
  }

  // A quad starts at even texels; one past the target's edge reads its last texel again, which adds no triangle.
  let corner: vec2<i32> = texel & vec2<i32>(~1);
  let last: vec2<i32> = vec2<i32>(textureDimensions(triangle_ids)) - 1;
  var seen: array<u32, 4>;
  var count: u32 = 0u;

  for (var lane: i32 = 0; lane < 4; lane++) {
    let id: u32 = textureLoad(triangle_ids, min(corner + vec2<i32>(lane & 1, lane >> 1), last), 0).x;
    var is_new: bool = id != 0u;

    for (var earlier: u32 = 0u; earlier < count; earlier++) {
      is_new = is_new && seen[earlier] != id;
    }

    if (is_new) {
      seen[count] = id;
      count++;
    }
  }

  return vec4<f32>(f32(count), 0.0, 0.0, 0.0);
}

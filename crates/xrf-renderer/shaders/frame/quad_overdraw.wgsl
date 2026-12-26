#import "common/fullscreen"

// Quad overdraw debug view: writes the number of triangles in each 2x2 quad of the G-buffer to the light target's red,
// from the triangle each pixel shades (`static/triangle_ids`, `grass/triangle_ids`), and zero for a pixel with neither
// static scene nor grass. The G-buffer shades a quad once per triangle in it, always with all four lanes for the
// derivatives.

#import "generated/frame/quad_overdraw"

@fragment
fn fs_quad_overdraw(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let texel: vec2<i32> = vec2<i32>(in.clip.xy);

  if (textureLoad(triangle_ids, texel, 0).x == 0u) {
    return vec4<f32>(0.0);
  }

  // A quad starts at even texels; one past the target's edge repeats the last texel, which adds no triangle.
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

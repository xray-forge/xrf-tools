// Full-screen pass: one triangle covering the target.

struct FullscreenVarying {
  @builtin(position) clip: vec4<f32>,
};

// Returns the clip position of a corner of the triangle.
fn fullscreen_corner(index: u32) -> vec4<f32> {
  let uv: vec2<f32> = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));

  return vec4<f32>(uv * 2.0 - 1.0, 0.0, 1.0);
}

@vertex
fn vs_fullscreen(@builtin(vertex_index) index: u32) -> FullscreenVarying {
  return FullscreenVarying(fullscreen_corner(index));
}

// Loads a frame target at a texel of the frame, clamped to the target's own size. A feature that is off binds a single
// texel in place of its target, which any texel then reads.
fn load_frame_target(frame_target: texture_2d<f32>, texel: vec2<i32>) -> vec4<f32> {
  return textureLoad(frame_target, min(texel, vec2<i32>(textureDimensions(frame_target)) - 1), 0);
}

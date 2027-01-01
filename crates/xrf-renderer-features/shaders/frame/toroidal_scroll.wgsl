#import "common/fullscreen"
#import "generated/frame/toroidal_scroll"

// Shifts a top-down map that moved by a whole step. Each texel copies the depth from its old position; one the map did
// not cover before keeps the pass's clear, the far plane, and is drawn afterwards.

@fragment
fn fs_shift(@builtin(position) position: vec4<f32>) -> @builtin(frag_depth) f32 {
  let source: vec2<i32> = vec2<i32>(position.xy) + vec2<i32>(shift.offset.xy);
  let size: i32 = i32(shift.offset.z);

  if (any(source < vec2<i32>(0)) || any(source >= vec2<i32>(size))) {
    discard;
  }

  return textureLoad(previous, source, 0);
}

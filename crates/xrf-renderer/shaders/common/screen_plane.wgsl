#import "common/camera"
#import "common/depth_plane"

// Plane of a drawn pixel's surface, read from the frame's depth around it. The G-buffer's normal may be bumped tens of
// degrees away from it. The depth is an argument, so each pass binds its own.

// Returns the view space point of a neighbouring texel, with one in `w` where something is drawn there.
fn screen_neighbour(depth_target: texture_depth_2d, texel: vec2<i32>, pixel: vec2<f32>) -> vec4<f32> {
  let depth: f32 = textureLoad(depth_target, texel, 0);

  return vec4<f32>(camera_view_position(pixel, max(depth, 1e-7)), select(0.0, 1.0, depth > 0.0));
}

// Returns the normal of the plane of a pixel's depth, in view space and facing the eye. Each axis uses the neighbour
// nearer along the view, so an edge does not bend it.
fn screen_plane_normal(
  depth_target: texture_depth_2d,
  texel: vec2<i32>,
  pixel: vec2<f32>,
  position: vec3<f32>
) -> vec3<f32> {
  let last: vec2<i32> = vec2<i32>(camera.viewport.xy) - 1;
  let x: vec2<i32> = vec2<i32>(1, 0);
  let y: vec2<i32> = vec2<i32>(0, 1);

  return surface_normal(
    position,
    screen_neighbour(depth_target, max(texel - x, vec2<i32>(0)), pixel - vec2<f32>(x)),
    screen_neighbour(depth_target, min(texel + x, last), pixel + vec2<f32>(x)),
    screen_neighbour(depth_target, max(texel - y, vec2<i32>(0)), pixel - vec2<f32>(y)),
    screen_neighbour(depth_target, min(texel + y, last), pixel + vec2<f32>(y)),
  );
}

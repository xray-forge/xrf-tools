#import "common/camera"
#import "common/fullscreen"
#import "common/scene_trace"
#import "common/noise"
#import "common/axis_frame"
#import "common/depth_plane"

// Ray-traced ambient occlusion at half the frame's size. A few short rays, cosine-weighted around each pixel's surface,
// are traced against the level's static geometry, the spawned models, alpha-tested leaves and the shadowed grass cards
// near the eye (`GrassCards`). The share that meets nothing within the radius is the visibility, written with the
// distance along the view, as the bitmask search does, for the same accumulation and filter.

// The normals, the depth and the frame's points at half size, and the occlusion's radius, spread and noise.
#import "generated/frame/vbao"
#import "common/math"

// Offset of a ray's origin from its surface in metres, and the offset added per metre of distance.
const LIFT: f32 = 0.03;
const LIFT_PER_METRE: f32 = 0.002;
// Offset in metres of a plant's rays, which clears the bumps of the ground around its foot as it sways.
const PLANT_LIFT: f32 = 0.3;

// Returns the view space point at a texel, clamped to the frame, with 0 in `w` where nothing is drawn.
fn shown_point(texel: vec2<i32>) -> vec4<f32> {
  let at: vec2<i32> = clamp(texel, vec2<i32>(0), vec2<i32>(textureDimensions(depth_target)) - 1);
  let depth: f32 = textureLoad(depth_target, at, 0);

  return vec4<f32>(camera_view_position(vec2<f32>(at) + 0.5, max(depth, 1e-7)), select(0.0, 1.0, depth > 0.0));
}

// Returns the visibility traced at a half-size pixel and its distance along the view.
fn trace_occlusion(clip: vec2<f32>) -> vec4<f32> {
  let pixel: vec2<f32> = floor(clip);
  // The frame's texel whose depth stands for the pixel.
  let texel: vec2<i32> = vec2<i32>(pixel) * 2;
  let center: vec4<f32> = shown_point(texel);

  if (center.w < 0.5) {
    return vec4<f32>(1.0, 0.0, 0.0, 1.0);
  }

  let position: vec3<f32> = center.xyz;
  let distance: f32 = -position.z;
  // Use the normal from the depth, facing the camera: a bumped normal casts rays into the flat surface under its bumps,
  // and a two-sided card's may face away.
  let surface: vec3<f32> = surface_normal(
    position,
    shown_point(texel - vec2<i32>(1, 0)),
    shown_point(texel + vec2<i32>(1, 0)),
    shown_point(texel - vec2<i32>(0, 1)),
    shown_point(texel + vec2<i32>(0, 1)),
  );
  let to_world: mat4x4<f32> = transpose(camera.view);
  // A plant's rays go around the world's up, as its light leans it, so only what stands above occludes it. A swaying
  // blade's own normal is random, and its rays would meet the ground and flicker.
  let is_plant: bool = has_gbuffer_flag(textureLoad(material_target, texel, 0).a, GBUFFER_FLAG_PLANT);
  let normal: vec3<f32> = select(normalize((to_world * vec4<f32>(surface, 0.0)).xyz), vec3<f32>(0.0, 1.0, 0.0), is_plant);
  let lift: f32 = select(LIFT, PLANT_LIFT, is_plant) + distance * LIFT_PER_METRE;
  let origin: vec3<f32> = camera.position.xyz + (to_world * vec4<f32>(position, 0.0)).xyz + normal * lift;
  // Axes around the normal.
  let frame: AxisFrame = axis_frame(normal);
  let across: vec3<f32> = frame.across;
  let along: vec3<f32> = frame.along;
  // A ray's cone starts as wide as the pixel's footprint.
  let cone: SceneCone = SceneCone(distance * occlusion.spread, 0.0);
  // Noise that turns every frame, gathered by the accumulation.
  let start: vec2<f32> = fract(gradient_noise_2(pixel) +
    vec2<f32>(occlusion.slice_noise, occlusion.step_noise));
  var open: f32 = 0.0;

  for (var ray: u32 = 0u; ray < occlusion.rays; ray++) {
    let sample: vec2<f32> = fract(start + f32(ray) * R2_STEPS);
    // Cosine-weighted, so the open share is the share of the hemisphere's light that reaches the point.
    let radius: f32 = sqrt(sample.x);
    let angle: f32 = sample.y * TAU;
    let direction: vec3<f32> = normalize(across * (radius * cos(angle)) + along * (radius * sin(angle)) +
      normal * sqrt(max(1.0 - sample.x, 0.0)));

    open += select(1.0, 0.0, trace_scene_blocked(origin, direction, occlusion.radius, cone, SCENE_NO_INSTANCE));
  }

  return vec4<f32>(open / f32(occlusion.rays), distance, 0.0, 1.0);
}

@fragment
fn fs_rtao(in: FullscreenVarying) -> @location(0) vec4<f32> {
  return trace_occlusion(in.clip.xy);
}


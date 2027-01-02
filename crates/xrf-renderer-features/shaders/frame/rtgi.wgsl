#import "common/camera"
#import "common/fullscreen"
#import "common/octahedral"
#import "common/scene_trace"
#import "common/noise"
#import "common/axis_frame"
#import "generated/common/sky"
#import "generated/frame/rtgi"
#import "common/math"
#import "common/luminance"

// Indirect light traced at the frame's size, used in place of the screen-space bounce where DLSS ray reconstruction
// denoises the frame. Each pixel casts one ray per frame, cosine-weighted around its bumped normal, against the level's
// static geometry, swaying trees and cut-outs taken whole; grass is passed through. The hit is lit as in the
// reflections, by the sun, the lamps and its baked sky visibility, which stands for further bounces. A miss adds
// nothing, since the sky lights the surface already.
//
// Every pixel has its own ray because ray reconstruction would keep a bright half-size ray, spread over a block, as a
// dot. The first target holds the light times the intensity and the distance along the view, as the bounce's filter
// writes them; the second the ray's length, zero for a miss, which the guides use as the diffuse hit distance.

// Offset of a ray's origin from its surface in metres, and the offset added per metre of distance.
const LIFT: f32 = 0.05;
const LIFT_PER_METRE: f32 = 0.002;
// Offset in metres of a plant's rays, which clears the bumps of the ground around its foot as it sways.
const PLANT_LIFT: f32 = 0.3;
// Most luminance a hit carries back, so a lamp's hot spot makes no firefly.
const RADIANCE_MOST: f32 = 8.0;

struct IndirectTargets {
  @location(0) light: vec4<f32>,
  @location(1) hit: f32,
};

@fragment
fn fs_rtgi(in: FullscreenVarying) -> IndirectTargets {
  let pixel: vec2<f32> = floor(in.clip.xy);
  let texel: vec2<i32> = vec2<i32>(pixel);
  let depth: f32 = textureLoad(depth_target, texel, 0);

  if (depth <= 0.0) {
    return IndirectTargets(vec4<f32>(0.0), 0.0);
  }

  let position: vec3<f32> = camera_view_position(vec2<f32>(texel) + 0.5, depth);
  let distance: f32 = -position.z;
  let to_world: mat4x4<f32> = transpose(camera.view);
  let is_plant: bool = has_gbuffer_flag(textureLoad(material_target, texel, 0).a, GBUFFER_FLAG_PLANT);
  let bumped: vec3<f32> = normalize((to_world * vec4<f32>(octahedral_decode(textureLoad(normal_target, texel, 0).xy),
    0.0)).xyz);
  // A plant's rays go around the world's up, as its light leans it.
  let normal: vec3<f32> = select(bumped, vec3<f32>(0.0, 1.0, 0.0), is_plant);
  let lift: f32 = select(LIFT, PLANT_LIFT, is_plant) + distance * LIFT_PER_METRE;
  let origin: vec3<f32> = camera.position.xyz + (to_world * vec4<f32>(position, 0.0)).xyz + normal * lift;
  let frame: AxisFrame = axis_frame(normal);
  let across: vec3<f32> = frame.across;
  let along: vec3<f32> = frame.along;
  let sample: vec2<f32> = fract(gradient_noise_2(pixel) +
    indirect.noise);
  let radius: f32 = sqrt(sample.x);
  let angle: f32 = sample.y * TAU;
  let direction: vec3<f32> = normalize(across * (radius * cos(angle)) + along * (radius * sin(angle)) +
    normal * sqrt(max(1.0 - sample.x, 0.0)));
  // A diffuse ray's cone is wide, so its hit is read coarsely.
  let cone: SceneCone = SceneCone(distance * 0.004, 0.5);
  let hit: SceneHit = trace_scene_ray(origin, direction, 0.0, indirect.reach, cone);

  if (hit.distance < 0.0) {
    return IndirectTargets(vec4<f32>(0.0, 0.0, 0.0, distance), 0.0);
  }

  let shown: vec3<f32> = shade_scene_hit(hit, direction, cone, lighting, material_lut, lut_sampler, sky_environment_0,
    sky_environment_1, sky_clamp);
  let carried: vec3<f32> = shown * min(1.0, RADIANCE_MOST / max(luminance(shown), 1e-4));

  return IndirectTargets(vec4<f32>(carried * indirect.intensity, distance), hit.distance);
}

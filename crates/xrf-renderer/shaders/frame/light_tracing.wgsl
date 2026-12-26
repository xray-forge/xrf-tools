#import "frame/light_selection"
#import "common/scene_trace"
#import "common/noise"
#import "common/axis_frame"
#import "generated/frame/light_tracing"
#import "generated/frame/light_tiles"
#import "frame/light_tiles"
#import "common/math"

// Ray-traced visibility of each shadowed light at a pixel, used in place of the visibility pass where DLSS ray
// reconstruction denoises the frame. Each light gets one ray towards a random point of its bulb, new every frame,
// traced against the static geometry, the spawned models and the nearby grass cards (`GrassCards`), with alpha-tested
// leaves. The ray stops the light's near plane short of it, like the atlas's faces, so the lamp's fitting casts
// nothing.
//
// A shadowed light takes the slot `frame/light_selection` gives it; contact shadows are not marched here.

// Offset of a ray's origin along the surface normal in metres, and the offset added per metre of distance, so the ray
// leaves its own surface.
const LIFT: f32 = 0.03;
const LIFT_PER_METRE: f32 = 0.002;
// Offset in metres of a plant's ray towards its light, which clears its own card and its neighbours'.
const PLANT_LIFT: f32 = 0.3;

// Returns the visible share of a shadowed light at a pixel, times the fade of its shadow map (`shadow_fade`): 1 where
// the ray reaches the bulb point chosen by `drawn`, 0 behind something solid, and in between through grass.
fn traced_seen(pixel: LitPixel, record: LightRecord, is_plant: bool, drawn: vec2<f32>) -> f32 {
  let to_world: mat4x4<f32> = transpose(camera.view);
  let distance: f32 = -pixel.position.z;
  let point: vec3<f32> = camera.position.xyz + (to_world * vec4<f32>(pixel.offset, 0.0)).xyz;
  let light: vec3<f32> = camera.position.xyz + (to_world * vec4<f32>(record.position.xyz, 0.0)).xyz;
  let to_light: vec3<f32> = normalize(light - point);
  let lift: vec3<f32> = select(
    normalize((to_world * vec4<f32>(pixel.normal, 0.0)).xyz) * (LIFT + distance * LIFT_PER_METRE),
    to_light * PLANT_LIFT,
    is_plant,
  );
  let origin: vec3<f32> = point + lift;
  // Random point on the disc the bulb shows to the pixel.
  let frame: AxisFrame = axis_frame(to_light);
  let across: vec3<f32> = frame.across;
  let along: vec3<f32> = frame.along;
  let bulb: f32 = sqrt(record.shadow.w);
  let radius: f32 = sqrt(drawn.x) * bulb;
  let angle: f32 = drawn.y * TAU;
  let target_point: vec3<f32> = light + (across * cos(angle) + along * sin(angle)) * radius;
  let toward: vec3<f32> = target_point - origin;
  let length_to: f32 = length(toward);
  // Stop at the light's near plane, since the atlas's faces leave out what is nearer.
  let reach: f32 = length_to - max(record.shadow.x, 0.0);

  let fade: f32 = shadow_fade(record, point - light);

  if (reach <= 0.0) {
    return fade;
  }

  let cone: SceneCone = SceneCone(camera_pixel_footprint(distance), bulb / max(length_to, 1e-3));

  // Leaves block a lamp's light whole, as in its shadow map.
  return fade * trace_scene_lit(origin, toward / length_to, reach, cone, SCENE_NO_INSTANCE, true);
}

// A workgroup a quarter of a listed tile.
@compute @workgroup_size(8, 8)
fn cs_visibility_traced(
  @builtin(workgroup_id) group: vec3<u32>,
  @builtin(local_invocation_id) local: vec3<u32>,
) {
  let entry: u32 = group.y * LIGHT_TILE_ROW + group.x;

  if (entry >= light_tile_args[LIGHT_TILE_COUNT]) {
    return;
  }

  let id: vec2<u32> = light_tile_quarter(screen_tile(light_tiles[entry]), group.z) + local.xy;

  if (any(id >= vec2<u32>(camera.viewport.xy))) {
    return;
  }

  let texel: vec2<i32> = vec2<i32>(id);
  let clip: vec2<f32> = vec2<f32>(id) + 0.5;
  let depth: f32 = textureLoad(depth_target, texel, 0);

  // The lights pass skips a pixel with nothing drawn.
  if (depth <= 0.0 || lights.count == 0u) {
    return;
  }

  let pixel: LitPixel = lit_pixel_by(clip, texel, depth, 0u, 0.0);
  let marks: f32 = textureLoad(material_target, texel, 0).a;
  let is_plant: bool = has_gbuffer_flag(marks, GBUFFER_FLAG_PLANT) || has_gbuffer_flag(marks, GBUFFER_FLAG_FLORA);
  let start: vec2<f32> = fract(gradient_noise_2(clip) +
    light_trace.noise.xy);
  var seen: array<f32, VISIBILITY_SLOTS> = array<f32, VISIBILITY_SLOTS>(1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0);
  var slot: u32 = 0u;
  var contacted: u32 = 0u;

  for (var index: u32 = 0u; index < counts[pixel.cluster] && slot < VISIBILITY_SLOTS; index++) {
    let record: LightRecord = records[items[pixel.cluster * LIGHT_CLUSTER_CAPACITY + index]];
    let light: ReachingLight = reaching_light(pixel, record);

    if (!is_reaching(record, light) || !takes_slot(light, take_contact(pixel, light, &contacted))) {
      continue;
    }

    seen[slot] = traced_seen(pixel, record, is_plant, fract(start + f32(slot) * R2_STEPS));
    slot++;
  }

  if (slot > 0u) {
    textureStore(light_visibility_out, texel, 0, vec4<f32>(seen[0], seen[1], seen[2], seen[3]));
  }

  if (slot > VISIBILITY_LAYER_SLOTS) {
    textureStore(light_visibility_out, texel, 1, vec4<f32>(seen[4], seen[5], seen[6], seen[7]));
  }
}

#import "common/camera"
#import "common/compute_grid"
#import "common/lighting"
#import "common/fog_colour"
#import "common/octahedral"
#import "common/reflection_end"
#import "common/reflection_trace"
#import "common/scene_light"
#import "common/display_transform"
#import "common/scene_trace"
#import "common/sky_box"
#import "common/water_rays"
#import "generated/frame/reflection_scene"
#import "generated/frame/scene_list"
#import "generated/frame/water_rays"
#import "generated/common/sky"

// Scene pass of the reflections. It traces the rays that the screen trace left unanswered (`TraceRequest`) against the
// level's geometry by hardware ray query, apart from the screen's walk so that neither pass holds idle lanes or the
// other's registers.
//
// A hit writes its pixel's answer over the sky that the trace wrote: the screen's weighted answer plus the hit's light
// by the share the screen left, the hit's length where the screen held less than half, and the trace's reason. A miss
// leaves the sky. A water request (`TRACE_REQUEST_WATER`) also meets the grass's cards where the view traces them, and
// is answered into the water's reflection with the grass it passes (`answer_water`).
//
// Rays come from a list (`cs_scene`, group 5), or, while every water pixel traces every frame, from a record per pixel
// (`cs_water_scene`, group 6, `common/water_rays`). A hit that a screen shows takes its colour from that screen: a
// surface's from the last frame's scene and depth, the water's from this frame's copy before the water.

// Returns the texel at which the screen drawn by `view_projection` shows a world point, with 1 in `w`, or zero where
// the point is off the screen or the depth there differs by more than `SOURCE_DEPTH_TOLERANCE` of the point's distance.
fn screen_place(point: vec3<f32>, view_projection: mat4x4<f32>) -> vec4<f32> {
  let clip: vec4<f32> = view_projection * vec4<f32>(point, 1.0);

  if (clip.w <= 0.0) {
    return vec4<f32>(0.0);
  }

  let uv: vec2<f32> = clip.xy / clip.w * vec2<f32>(0.5, -0.5) + 0.5;

  if (any(uv < vec2<f32>(0.0)) || any(uv > vec2<f32>(1.0))) {
    return vec4<f32>(0.0);
  }

  let size: vec2<f32> = camera.viewport.xy;
  let texel: vec2<i32> = clamp(vec2<i32>(uv * size), vec2<i32>(0), vec2<i32>(size) - 1);
  let stored: f32 = textureLoad(screen_depth, texel, 0);

  if (stored <= 0.0 || abs(camera_view_distance(stored) - clip.w) > SOURCE_DEPTH_TOLERANCE * clip.w) {
    return vec4<f32>(0.0);
  }

  return vec4<f32>(vec2<f32>(texel), 0.0, 1.0);
}

// Returns the light the last frame showed at a surface ray's hit, with 1 in `w`: its tonemap undone at that frame's
// scale and its fog removed, as the screen hits read it (`remembered_radiance`). Zero where that frame did not show the
// point or lost it in its fog.
fn remembered_light(point: vec3<f32>) -> vec4<f32> {
  let place: vec4<f32> = screen_place(point, camera.view_projection_previous);

  if (place.w < 0.5) {
    return vec4<f32>(0.0);
  }

  let position: vec3<f32> = (camera.view * vec4<f32>(point, 1.0)).xyz;
  let fog: f32 = fog_amount_at(lighting, position, point.y);

  if (fog > SOURCE_FOG_LIMIT) {
    return vec4<f32>(0.0);
  }

  let scale: f32 = previous_scale(lighting, exposure);
  let shown: vec3<f32> = scene_light(textureLoad(screen_scene, vec2<i32>(place.xy), 0).rgb, scale);
  let fog_seen: vec3<f32> = fog_for_display(lighting,
    fog_color_at(lighting, position, normalize(point - camera.position.xyz), point.y));

  return vec4<f32>(source_unfogged(shown, fog, fog_seen), 1.0);
}

// Sets how many times longer the listed pixels wait for their turn next frame: by how much this frame's rays, had they
// not waited, overrun the list. An overrun would drop the pixels drawn last, as a block of the screen left with its
// older reflection.
fn keep_trace_wait() {
  let wait: u32 = clamp(trace_request_head[TRACE_REQUEST_WAIT], 1u, TRACE_REQUEST_WAIT_MOST);
  let asked: f32 = f32(trace_request_head[0]) * f32(wait);
  let room: f32 = f32(arrayLength(&trace_requests)) * TRACE_REQUEST_FILL;

  trace_request_head[TRACE_REQUEST_WAIT] = clamp(u32(ceil(asked / room)), 1u, TRACE_REQUEST_WAIT_MOST);
}

// Traces the water's per-pixel rays (`WaterRays`), one thread per drawn pixel. The ray starts at the water's depth,
// lifted along the normal its reflection leaves by. A pixel with no ray this frame, or with no water, is skipped.
@compute @workgroup_size(8, 8)
fn cs_water_scene(@builtin(global_invocation_id) id: vec3<u32>) {
  if (all(id.xy == vec2<u32>(0u))) {
    settle_water_calibration();
  }

  let size: vec2<u32> = vec2<u32>(camera.viewport.xy);
  let at: u32 = water_ray_at(id.xy);

  if (any(id.xy >= size) || at + WATER_RAY_WORDS > arrayLength(&water_rays)) {
    return;
  }

  let last: u32 = water_rays[at + 3u];
  // A record's frame stamp wraps, so an old record can look current; a pixel with no water must still be skipped, or
  // its hit would mark it as water.
  let depth: f32 = textureLoad(water_depth, vec2<i32>(id.xy), 0);

  if (!is_water_ray_of(last, water_rays_frame.frame) || depth <= 0.0) {
    return;
  }

  let centre: vec2<f32> = (vec2<f32>(id.xy) + 0.5) / vec2<f32>(size);
  let world: vec3<f32> = camera_unproject(vec2<f32>(centre.x * 2.0 - 1.0, 1.0 - centre.y * 2.0), depth);
  let toward: vec3<f32> = normalize(octahedral_decode(unpack2x16snorm(water_rays[at])));
  // The normal of a mirror is the difference of its reflected and view directions.
  let leaving: vec3<f32> = toward - normalize(world - camera.position.xyz);
  let normal: vec3<f32> = select(vec3<f32>(0.0, 1.0, 0.0), normalize(leaving), dot(leaving, leaving) > 1e-8);
  let distance: f32 = -(camera.view * vec4<f32>(world, 1.0)).z;
  let pixel_angle: f32 = 2.0 / (camera.projection[1][1] * camera.viewport.y);
  var request: TraceRequest;

  request.origin = pack_trace_request_origin(world + normal * TRACED_LIFT);
  request.reach = pack2x16float(vec2<f32>(water_rays_frame.trace_distance, 0.0)) | (last << 16u);
  request.cone = pack2x16float(vec2<f32>(distance * pixel_angle, pixel_angle));
  request.toward = water_rays[at];
  request.pixel = id.x | (id.y << 16u);
  request.screen = vec2<u32>(water_rays[at + 1u], water_rays[at + 2u]);
  request.hit_end = TRACE_REQUEST_WATER | (pack2x16float(vec2<f32>(water_rays_frame.sky_share, 0.0)) & 0xffffu);

  let measured: vec2<f32> = trace_water_request(request, water_calibration_ratio());

  if (measured.y > 0.0) {
    let slot: u32 = (water_rays_frame.frame & 1u) * 2u;

    atomicAdd(&water_calibration[slot], u32(measured.x * WATER_CALIBRATION_STEPS));
    atomicAdd(&water_calibration[slot + 1u], u32(measured.y * WATER_CALIBRATION_STEPS));
  }
}

// Calibration of the traced light of the water's hits to the screen's. Where the screen's share fades into the trace's,
// the displayed luminances of both are summed per frame, in two slots alternating by the frame's parity. Their ratio,
// in the fifth word, eases towards each frame's within `WATER_CALIBRATION_BOUNDS`. It hides the line that light missing
// from the trace (occlusion, grass shadows, indirect light) would draw where the two meet.
//
// A step is a 256th of a displayed unit, so a 4K screen's whole edge band near 1 fits a word. A frame counts from 64
// units of traced light.
const WATER_CALIBRATION_STEPS: f32 = 256.0;
const WATER_CALIBRATION_LEAST: f32 = 64.0 * WATER_CALIBRATION_STEPS;
const WATER_CALIBRATION_EASING: f32 = 0.1;
const WATER_CALIBRATION_BOUNDS: vec2<f32> = vec2<f32>(0.5, 2.0);
const WATER_CALIBRATION_RATIO: u32 = 4u;

// Returns the ratio that scales the traced light to the screen's, or 1 where none is stored.
fn water_calibration_ratio() -> f32 {
  let ratio: f32 = bitcast<f32>(atomicLoad(&water_calibration[WATER_CALIBRATION_RATIO]));

  return select(1.0, ratio, ratio >= WATER_CALIBRATION_BOUNDS.x && ratio <= WATER_CALIBRATION_BOUNDS.y);
}

// Eases the ratio towards the last frame's sums, if enough of the water showed both, and clears them.
fn settle_water_calibration() {
  let slot: u32 = ((water_rays_frame.frame + 1u) & 1u) * 2u;
  let screen: f32 = f32(atomicLoad(&water_calibration[slot]));
  let traced: f32 = f32(atomicLoad(&water_calibration[slot + 1u]));

  if (traced >= WATER_CALIBRATION_LEAST) {
    let wanted: f32 = clamp(screen / traced, WATER_CALIBRATION_BOUNDS.x, WATER_CALIBRATION_BOUNDS.y);

    atomicStore(&water_calibration[WATER_CALIBRATION_RATIO],
      bitcast<u32>(mix(water_calibration_ratio(), wanted, WATER_CALIBRATION_EASING)));
  }

  atomicStore(&water_calibration[slot], 0u);
  atomicStore(&water_calibration[slot + 1u], 0u);
}

// Traces a water request against the level's geometry and the grass's cards and writes its answer, with the traced
// light scaled by `calibration`. Returns the luminances measured by `answer_water`.
fn trace_water_request(request: TraceRequest, calibration: f32) -> vec2<f32> {
  let toward: vec3<f32> = normalize(octahedral_decode(unpack2x16snorm(request.toward)));
  let cone: SceneCone = request_cone(request);
  let screen: vec4<f32> = vec4<f32>(unpack2x16float(request.screen.x), unpack2x16float(request.screen.y));
  let pixel: vec2<u32> = vec2<u32>(request.pixel & 0xffffu, request.pixel >> 16u);
  let reach: f32 = unpack2x16float(request.reach).x;

  return answer_water(request, toward, cone,
    trace_water_ray(trace_request_origin(request.origin), toward, 0.0, reach, cone), screen, pixel, calibration);
}

// Unpacks a request's cone.
fn request_cone(request: TraceRequest) -> SceneCone {
  let cone: vec2<f32> = unpack2x16float(request.cone);

  return SceneCone(cone.x, cone.y);
}

@compute @workgroup_size(64)
fn cs_scene(@builtin(global_invocation_id) id: vec3<u32>) {
  let index: u32 = indirect_index(id, TRACE_REQUEST_WORKGROUP);

  if (index == 0u) {
    keep_trace_wait();
  }

  if (index >= min(trace_request_head[0], arrayLength(&trace_requests))) {
    return;
  }

  let request: TraceRequest = trace_requests[index];
  if ((request.hit_end & TRACE_REQUEST_WATER) != 0u) {
    // Group 6 is not bound for listed rays, so their traced light is not calibrated.
    trace_water_request(request, 1.0);

    return;
  }

  let toward: vec3<f32> = normalize(octahedral_decode(unpack2x16snorm(request.toward)));
  let cone: SceneCone = request_cone(request);
  let screen: vec4<f32> = vec4<f32>(unpack2x16float(request.screen.x), unpack2x16float(request.screen.y));
  let pixel: vec2<u32> = vec2<u32>(request.pixel & 0xffffu, request.pixel >> 16u);
  let origin: vec3<f32> = trace_request_origin(request.origin);
  // The ray's reach, then the length of the screen's answer.
  let lengths: vec2<f32> = unpack2x16float(request.reach);
  let hit: SceneHit = trace_scene_ray(origin, toward, 0.0, lengths.x, cone);

  if (hit.distance < 0.0) {
    return;
  }

  let remembered: vec4<f32> = remembered_light(origin + toward * hit.distance);
  var shown: vec3<f32> = remembered.rgb;

  if (remembered.w < 0.5) {
    shown = shade_scene_hit(hit, toward, cone, lighting, material_lut, lut_sampler, sky_environment_0,
      sky_environment_1, sky_clamp);
  }
  let fog: f32 = path_fog(lighting, hit.distance);
  let met: vec3<f32> =
    fog_mixed(lighting, shown * min(1.0, RADIANCE_LIMIT / traced_luminance(shown)), fog_light(lighting, toward), fog);

  let answer: vec4<f32> = vec4<f32>(screen.rgb + met * (1.0 - screen.w),
    select(hit.distance, lengths.y, screen.w > 0.5));
  let mates: u32 = request.hit_end >> TRACE_REQUEST_MATES_SHIFT;
  let quad: vec2<u32> = pixel & vec2<u32>(~1u);

  textureStore(traced_out, pixel, answer);
  textureStore(ends_out, pixel, vec4<f32>(reflection_end_value(request.hit_end & TRACE_REQUEST_REASON), 0.0, 0.0, 0.0));

  // Under ray budgets, the answer also goes to the pixels of the quad that share it.
  for (var corner: u32 = 0u; corner < 4u; corner++) {
    if ((mates & (1u << corner)) != 0u) {
      textureStore(traced_out, quad + vec2<u32>(corner & 1u, corner >> 1u), answer);
    }
  }
}

// Share of the screen's width and height over which a water hit fades from the screen's colour to its traced light at
// the screen's edge, as HDRP's screen space reflections fade into their fallback.
const SCREEN_EDGE_FADE: f32 = 0.1;

// Returns the displayed colour of a water hit in the frame's copy before the water, with its share of the answer in
// `w`: zero where it is not shown, fading over `SCREEN_EDGE_FADE` to the edge.
fn screen_shown_at(point: vec3<f32>) -> vec4<f32> {
  let place: vec4<f32> = screen_place(point, camera.view_projection);

  if (place.w < 0.5) {
    return vec4<f32>(0.0);
  }

  let uv: vec2<f32> = (place.xy + 0.5) / camera.viewport.xy;
  let edge: vec2<f32> = min(uv, 1.0 - uv);

  return vec4<f32>(scene_shown(textureLoad(screen_scene, vec2<i32>(place.xy), 0).rgb),
    smoothstep(0.0, SCREEN_EDGE_FADE, min(edge.x, edge.y)));
}

// Writes the answer of a water ray under the screen's weighted answer. A hit takes the screen's colour where it is
// shown, else its own light, tonemapped like the scene copy that the water reads; a ray that met nothing takes the sky.
// Grass, a card it hit or the blades it passed, is lit as the frame's tufts and laid over. A ray that met neither
// geometry nor grass writes nothing and keeps the pass's sky.
//
// The distance is where the mirror shows the grass or the hit, or the screen's own where it met something. The traced
// light is scaled by `calibration`. Returns the displayed luminance of the screen and of the trace, before the
// calibration, where one fades into the other, else zero.
fn answer_water(request: TraceRequest, toward: vec3<f32>, cone: SceneCone, hit: SceneHit, screen: vec4<f32>,
  pixel: vec2<u32>, calibration: f32) -> vec2<f32> {
  let is_card: bool = is_scene_grass_card(hit);
  let is_met: bool = hit.distance >= 0.0;
  let start: vec3<f32> = trace_request_origin(request.origin);
  // The ray's reach, then the length of the screen's answer.
  let lengths: vec2<f32> = unpack2x16float(request.reach);
  var grass: SceneGrassPassed;

  if (is_card) {
    grass = scene_card_grass(hit, cone.width + cone.spread * hit.distance);
  } else {
    grass = scene_grass_passed(start, toward, select(lengths.x, hit.distance, is_met), is_met);
  }

  if (!is_met && grass.opacity <= 0.0) {
    return vec2<f32>(0.0);
  }

  var measured: vec2<f32> = vec2<f32>(0.0);

  let scale: f32 = frame_scale(lighting, exposure);
  let fog_seen: vec3<f32> = fog_for_display(lighting, fog_light(lighting, toward));
  // The sky as the water's own pass writes it, converted for the frame's display.
  var behind: vec3<f32> = picture_for_display(
    reflected_sky(toward, lighting, sky_cube_0, sky_cube_1, sky_clamp) * trace_request_sky_share(request.hit_end),
    lighting.display,
  );

  if (is_met) {
    let seen: vec4<f32> = screen_shown_at(hit.position);

    // Light the hit itself where the screen is not the whole answer, with the screen's colour over it by its share. A
    // card the screen shows takes the screen's blades by the same share.
    if (!is_card && seen.w < 1.0) {
      let shown: vec3<f32> = shade_scene_hit(hit, toward, cone, lighting, material_lut, lut_sampler, sky_environment_0,
        sky_environment_1, sky_clamp);
      let lit: vec3<f32> = shown_from_light(
        fog_mixed(lighting, shown, fog_seen, path_fog(lighting, hit.distance)), scale);

      measured = select(vec2<f32>(0.0), vec2<f32>(shown_luminance(seen.rgb), shown_luminance(lit)), seen.w > 0.0);
      behind = lit * calibration;
    }

    // The sky behind a card must not come between its blades and the screen's colour over them.
    behind = select(mix(behind, seen.rgb, seen.w), seen.rgb, is_card && seen.w > 0.0);
    grass.opacity = select(grass.opacity, grass.opacity * (1.0 - seen.w), is_card);
  }

  var met_length: f32 = hit.distance;

  if (grass.opacity > 0.0) {
    let lit: vec3<f32> = shade_scene_grass(grass, start, toward, lighting, material_lut, lut_sampler,
      sky_environment_0, sky_environment_1, sky_clamp);

    behind = mix(behind,
      shown_from_light(fog_mixed(lighting, lit, fog_seen, path_fog(lighting, grass.entry)), scale) * calibration,
      grass.opacity);
    met_length = select(met_length, grass.entry, !is_met || grass.opacity > 0.5);
  }

  let origin: vec3<f32> = (camera.view * vec4<f32>(start, 1.0)).xyz;
  let along: f32 = -origin.z * (1.0 + met_length / max(length(origin), 1e-4));

  textureStore(traced_out, pixel, vec4<f32>(screen.rgb + behind * (1.0 - screen.w),
    select(along, lengths.y, lengths.y > 0.0)));

  return measured;
}

// Returns a displayed colour's luminance by the Rec. 709 weights.
fn shown_luminance(colour: vec3<f32>) -> f32 {
  return dot(colour, vec3<f32>(0.2126, 0.7152, 0.0722));
}

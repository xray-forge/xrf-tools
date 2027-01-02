#import "common/depth_plane"
#import "common/noise"
#import "common/water_surface"
#import "common/scene_light"
#import "common/display_transform"
#import "common/water_refractive"
#import "common/trace_requests"
#import "common/water_rays"
#import "common/water_reflection_read"
#import "generated/static/water_reflection"

// March of the reflection over the pyramid of the frame's nearest depth: its reach in metres, and the cells it may
// cross for each of the settings' march steps (`RefractiveWater::march_steps`). Hits and probable answers are judged as
// for the surfaces' rays (`HIT_THICKNESS`, `probable_behind`).
const MARCH_REACH: f32 = 150.0;
const MARCH_CROSSINGS: u32 = 4u;

// Distance in metres within which a surface is not reflected, since what the viewer holds would be there.
const MARCH_NEAREST: f32 = 1.3;

// Metres a surface may stand in front of what lies under the water's start and still answer a ray that ran out over the
// ground.
const MARCH_GROUND_FRONT: f32 = 2.0;

// Share of the reflection kept from the last frames, and the reduction where the ray met the sky.
const REFLECTION_HISTORY: f32 = 0.97;
const REFLECTION_SKY_HISTORY: f32 = 0.2;

// Pixels of motion over which the history fades out entirely, so a fast turn redraws the reflection instead of smearing
// it.
const HISTORY_MOTION: f32 = 40.0;

// Largest cosine between a met surface's normal and the ray before the trace answers instead of the screen.
const FACING_AWAY: f32 = 0.1;

// Radius in pixels of the window whose fresh pixels bound a pixel's history.
const FRESH_WINDOW: i32 = 2;

// Distance that marks a pixel holding last frame's reflection, because it was off its turn to trace or the list was
// full.
const WATER_HELD: f32 = -2.0;

// Returns where a pixel's reflected point stood on the last frame's screen: `met_distance` along its view, or far off
// at the sky where that is not positive.
fn previous_place(uv: vec2<f32>, eye: vec3<f32>, met_distance: f32) -> vec2<f32> {
  let hit_distance: f32 = select(met_distance, 1e5, met_distance <= 0.0);
  let along: vec3<f32> = eye * (hit_distance / max(-eye.z, 1e-4));
  let rotation: mat3x3<f32> = transpose(mat3x3<f32>(camera.view[0].xyz, camera.view[1].xyz, camera.view[2].xyz));
  let world_hit: vec4<f32> = vec4<f32>(camera.position.xyz + rotation * along, 1.0);
  let now: vec4<f32> = camera.motion_current * world_hit;
  let before: vec4<f32> = camera.motion_previous * world_hit;

  return uv - (now.xy / now.w - before.xy / before.w) * vec2<f32>(0.5, -0.5);
}

// Returns whether a place is off the last frame's screen.
fn is_off_screen(previous: vec2<f32>) -> bool {
  return any(previous < vec2<f32>(0.0)) || any(previous > vec2<f32>(1.0));
}

// Returns the distance the history holds at a place on the last frame's screen, 0 off it or where no water was drawn.
fn history_distance(previous: vec2<f32>) -> f32 {
  let size: vec2<f32> = camera.viewport.xy;
  let pixel: vec2<i32> = vec2<i32>(clamp(floor(previous * size), vec2<f32>(0.0), size - 1.0));

  return select(textureLoad(reflection_history, pixel, 0).a, 0.0, is_off_screen(previous));
}

// Returns where a held pixel's reflection stood on the last frame's screen, its distance being unknown this frame.
//
// It is looked up first as the sky, then again at the distance the history holds there, so a near reflection follows
// the eye's motion.
fn held_place(uv: vec2<f32>, eye: vec3<f32>) -> vec2<f32> {
  let far: vec2<f32> = previous_place(uv, eye, -1.0);
  let kept: f32 = history_distance(far);

  if (kept <= 0.0 || kept >= SKY_DISTANCE) {
    return far;
  }

  let near: vec2<f32> = previous_place(uv, eye, kept);

  return select(far, near, history_distance(near) > 0.0);
}

// Returns the distance along the view at which the mirror shows a hit `travelled` metres from a view-space point of the
// water. The reflection's motion follows that point.
fn mirrored_distance(position: vec3<f32>, travelled: f32) -> f32 {
  return -position.z * (1.0 + travelled / max(length(position), 1e-4));
}

// Limits under which a water pixel is dim and still. The first is the share of light it reflects, the flat normal's
// fresnel cubed times the reflectivity, as the surface mixes it. The second is its motion since the last frame, in
// pixels. Such a pixel waits `dim_turns` times its turns between rays, as the surfaces' do, and holds its history
// meanwhile.
const WATER_DIM_SHARE: f32 = 0.15;
const WATER_DIM_STILL: f32 = 2.0;

// Returns the frames a water pixel waits between its rays, multiplied by the list's `wait` where the requested rays
// overrun its room.
fn water_trace_interleave(world: vec3<f32>, normal: vec3<f32>, wait: u32) -> u32 {
  let turns: u32 = max(refractive.trace_interleave, 1u) * wait;

  if (refractive.dim_turns <= 1u) {
    return turns;
  }

  let to_point: vec3<f32> = normalize(world - camera.position.xyz);
  let fresnel: f32 = pow(saturate(dot(reflect(to_point, normal), to_point)), 3.0);
  let now: vec4<f32> = camera.motion_current * vec4<f32>(world, 1.0);
  let before: vec4<f32> = camera.motion_previous * vec4<f32>(world, 1.0);
  let moved: f32 = length((now.xy / now.w - before.xy / before.w) * 0.5 * camera.viewport.xy);
  let is_still_dim: bool = fresnel * refractive.reflectivity < WATER_DIM_SHARE && moved < WATER_DIM_STILL;

  return select(turns, turns * refractive.dim_turns, is_still_dim);
}

// Returns whether a pixel the screen does not answer traces this frame, once in `turns` frames.
//
// Turns are scattered (`trace_turn_of`), so every held pixel has fresh ones around it. The scene pass traces the listed
// rays packed, so scattering costs nothing.
fn is_water_trace_turn(pixel: vec2<f32>, turns: u32) -> bool {
  return is_on_trace_turn(vec2<u32>(pixel), turns, refractive.trace_frame);
}

// Lists a water pixel's ray for the scene pass, where the screen answers it only in part or not at all, and returns
// whether the list had room.
//
// The ray leaves the lifted point along the flat reflection as far as the trace reaches. It is a pixel wide at the
// start and widens by the pixel's angle. `answer` is the screen's colour, weighed by `share`, with the distance along
// the view of its hit, negative for none.
fn request_water_trace(pixel: vec2<f32>, world: vec3<f32>, normal: vec3<f32>, toward: vec3<f32>, distance: f32,
  answer: vec4<f32>, share: f32) -> bool {
  let pixel_angle: f32 = 2.0 / (camera.projection[1][1] * camera.viewport.y);
  var request: TraceRequest;

  request.origin = pack_trace_request_origin(world + normal * TRACED_LIFT);
  request.reach = pack2x16float(vec2<f32>(refractive.trace_distance, answer.w));
  request.cone = pack2x16float(vec2<f32>(distance * pixel_angle, pixel_angle));
  request.toward = pack2x16snorm(octahedral_encode(toward));
  request.pixel = u32(pixel.x) | (u32(pixel.y) << 16u);
  request.screen = trace_request_screen(answer.rgb, share);
  request.hit_end = TRACE_REQUEST_WATER | (pack2x16float(vec2<f32>(water.reflection, 0.0)) & 0xffffu);

  return list_trace_request(request);
}

// Writes a pixel's ray record instead of a request when every pixel traces every frame (`common/water_rays`): the
// direction, the screen's colour weighed by `share`, the distance along the view of its hit, negative for none, and the
// frame.
fn write_water_ray(pixel: vec2<u32>, toward: vec3<f32>, answer: vec4<f32>, share: f32) {
  let at: u32 = water_ray_at(pixel);

  if (at + WATER_RAY_WORDS > arrayLength(&water_rays)) {
    return;
  }

  let screen: vec2<u32> = trace_request_screen(answer.rgb, share);

  water_rays[at] = pack2x16snorm(octahedral_encode(toward));
  water_rays[at + 1u] = screen.x;
  water_rays[at + 2u] = screen.y;
  water_rays[at + 3u] = water_ray_last(answer.w, refractive.trace_frame);
}

// Marks the pixel's record as holding no ray this frame, when every pixel traces every frame.
fn write_no_water_ray(pixel: vec2<u32>) {
  let at: u32 = water_ray_at(pixel);

  if (at + WATER_RAY_WORDS > arrayLength(&water_rays)) {
    return;
  }

  water_rays[at + 3u] = water_ray_none(refractive.trace_frame);
}

@vertex
fn vs_water(@builtin(vertex_index) vertex_index: u32, @builtin(instance_index) instance_index: u32) -> WaterVarying {
  return water_vertex(vertex_index, instance_index, water);
}

// Returns the view-space point at a place on the screen and a distance along the view. It includes the projection's
// off-centre terms, which the temporal jitter moves, so it inverts `ray_screen_point`.
fn view_point(at: vec2<f32>, distance: f32) -> vec3<f32> {
  let ndc: vec2<f32> = (at * 2.0 - 1.0) * vec2<f32>(1.0, -1.0);
  let centred: vec2<f32> = ndc + vec2<f32>(camera.projection[2][0], camera.projection[2][1]);

  return vec3<f32>(centred.x / camera.projection[0][0], centred.y / camera.projection[1][1], -1.0) * distance;
}

// Returns the view-space point the screen shows at a place.
fn screen_point(at: vec2<f32>) -> vec3<f32> {
  return view_point(at, scene_distance(at, depth_target));
}

// Returns whether the surface at a place on the screen faces away from the ray that met it, so the mirror cannot see
// it, as with a stone's sunlit top over the water.
//
// The normal comes from the depth's slope towards the nearer neighbour on each axis, so an edge does not tilt it.
fn is_facing_away(at: vec2<f32>, direction: vec3<f32>) -> bool {
  let texel: vec2<f32> = 1.0 / camera.viewport.xy;
  let centre: vec3<f32> = screen_point(at);
  let normal: vec3<f32> = surface_normal(
    centre,
    vec4<f32>(screen_point(at - vec2<f32>(texel.x, 0.0)), 1.0),
    vec4<f32>(screen_point(at + vec2<f32>(texel.x, 0.0)), 1.0),
    vec4<f32>(screen_point(at - vec2<f32>(0.0, texel.y)), 1.0),
    vec4<f32>(screen_point(at + vec2<f32>(0.0, texel.y)), 1.0),
  );

  return dot(normal, direction) > FACING_AWAY;
}

// Marches a reflected ray from a view-space point of the water and returns the hit's place on the screen, its distance,
// and the confidence in it.
//
// The ray walks the pyramid of the frame's nearest depth as the surfaces' rays do (`ray_walk`), so a cable a pixel wide
// stops it, and it passes behind thin things. A ray that goes behind a plant's texel counts as a hit, because the texel
// stands for a whole crown or reed bed.
//
// The confidence is 1 on a hit, `probable_behind` where the ray went behind something and stayed there, and 1 where it
// ran its reach out over the ground. The result is 0 where it left the screen, met only the sky, ran out of crossings,
// or met something nearer than `MARCH_NEAREST`. The ray is squeezed across near the screen's sides unless the eye looks
// down.
fn march_reflection(start: vec3<f32>, direction: vec3<f32>, uv: vec2<f32>) -> vec4<f32> {
  // A ray towards the eye stops before the near plane instead of wrapping behind it.
  let reach: f32 = select(MARCH_REACH, min(MARCH_REACH, (-0.1 - start.z) / direction.z), direction.z > 0.0);
  let origin: vec3<f32> = ray_screen_point(start);
  var toward: vec3<f32> = ray_screen_point(start + direction * max(reach, 1e-3)) - origin;
  let edges: vec2<f32> = 1.0 - smoothstep(vec2<f32>(0.9), vec2<f32>(1.0), vec2<f32>(uv.x, 1.0 - uv.x));
  let looking_down: f32 = saturate(-camera.view[1].z * 3.0);

  toward.x *= saturate(edges.x * edges.y + looking_down);

  let walk: RayWalk = ray_walk(nearest_depth, material_target, true, origin, toward,
    refractive.march_steps * MARCH_CROSSINGS, HIT_THICKNESS);
  let at: vec2<f32> = walk.position.xy;

  if (walk.end == END_OFF_SCREEN || any(at < vec2<f32>(0.0)) || any(at > vec2<f32>(1.0))) {
    return vec4<f32>(0.0);
  }

  let pixel: vec2<i32> = walk_pixel(at);
  let distance: f32 = scene_distance(at, depth_target);

  if (textureLoad(depth_target, pixel, 0) <= 0.0 || distance <= MARCH_NEAREST) {
    return vec4<f32>(0.0);
  }

  if (walk.is_met) {
    return vec4<f32>(at, distance, 1.0);
  }

  // Not behind a plant, which the walk counts as met.
  if (walk.end == END_UNCERTAIN) {
    return vec4<f32>(at, distance,
      probable_behind(walk.behind, HIT_THICKNESS.x + distance * HIT_THICKNESS.y, distance, false));
  }

  // Only a ray that ran its reach out over the ground ends in front of it. One that ran out of crossings may be behind
  // anything, so the trace or the sky answers it.
  let is_ground: bool = walk.end == END_FAR && scene_distance(origin.xy, depth_target) - MARCH_GROUND_FRONT < distance;

  return select(vec4<f32>(0.0), vec4<f32>(at, distance, 1.0), is_ground);
}

// Returns the drawn texel of a walk's place on the screen.
fn walk_pixel(at: vec2<f32>) -> vec2<i32> {
  let size: vec2<f32> = camera.viewport.xy;

  return vec2<i32>(clamp(floor(at * size), vec2<f32>(0.0), size - 1.0));
}

// Draws the scene the water's flat surface reflects, with the distance along the view of what it met.
//
// It is marched over the screen as it stood before the water, faded towards the top of the screen and into the fog,
// with the sky where the ray met nothing. A ray the screen answers only in part is listed for the scene pass, whose hit
// replaces the sky.
@fragment
fn fs_water_reflection(in: WaterVarying) -> @location(0) vec4<f32> {
  let position: vec3<f32> = (camera.view * vec4<f32>(in.world, 1.0)).xyz;
  let fog: f32 = select(0.0, fog_amount(lighting, position), lighting.params.y > 0.5);
  let texel: vec2<i32> = vec2<i32>(in.clip.xy);

  // Writing storage delays the depth test until after the fragment shades, so a fragment behind the scene is discarded
  // here, before it marches or lists a ray.
  if (fog >= 1.0 || in.clip.z < textureLoad(nearest_water, texel, 0) || in.clip.z <= textureLoad(depth_target, texel, 0)) {
    discard;
  }

  // Marks the water as seen (`WaterVisibility`). The word is read first, so a core writes it about once a frame instead
  // of once a pixel.
  if (water_seen == 0u) {
    water_seen = 1u;
  }

  let size: vec2<f32> = camera.viewport.xy;
  let uv: vec2<f32> = (floor(in.clip.xy) + 0.5) / size;
  let normal: vec3<f32> = normalize(in.normal);
  let eye: vec3<f32> = normalize(position);
  let normal_view: vec3<f32> = normalize((camera.view * vec4<f32>(normal, 0.0)).xyz);
  let reflected: vec3<f32> = reflect(eye, normal_view);
  let to_point: vec3<f32> = normalize(in.world - camera.position.xyz);
  let flat_reflected: vec3<f32> = reflect(to_point, normal);
  // Rays towards the eye are not marched, since the screen does not show what they reach, and the screen's answer fades
  // out towards them. The trace takes every ray, even a dim one: leaving rays towards the eye to the sky would cut
  // reflections off in a circle around the eye.
  let away: f32 = smoothstep(-0.1, -0.4, dot(-eye, reflected));
  let is_away: bool = away > 0.0;
  // A branch, since a select would march every ray.
  let is_traced: bool = refractive.trace_distance > 0.0;
  var hit: vec4<f32> = vec4<f32>(0.0);

  if (is_away) {
    hit = march_reflection(position, reflected, uv);
  }

  // When every ray is traced, the screen answers only for grass past its cards (`plant_reach`, from the eye), which the
  // level's trace does not hold. A traced hit is lit on the side the ray meets, and shows a reed's blades or a far
  // crown's gaps instead of their screen silhouette.
  if (is_traced && refractive.fully_traced != 0u && hit.w > 0.0 &&
    (!has_gbuffer_flag(textureLoad(material_target, walk_pixel(hit.xy), 0).a, GBUFFER_FLAG_GRASS) ||
      length(view_point(hit.xy, hit.z)) < refractive.plant_reach)) {
    hit = vec4<f32>(0.0);
  }
  // The sky's picture is converted by the frame's display, so the reflection holds light throughout, as the screen's
  // and the trace's answers do.
  let sky: vec3<f32> = picture_for_display(
    reflected_sky(flat_reflected, lighting, sky_cube_0, sky_cube_1, sky_clamp) * water.reflection,
    lighting.display,
  );
  // The screen answers first. The trace takes what it misses (off the screen, the sky, past its reach) and any surface
  // facing away from the ray.
  let is_met: bool = hit.w > 0.0 && !(is_traced && is_away && is_facing_away(hit.xy, reflected));
  let screen_share: f32 = select(0.0, saturate(hit.y * 5.0) * away * hit.w, is_met);
  var scene: vec3<f32> = vec3<f32>(0.0);
  var share: f32 = 0.0;

  if (screen_share > 0.0) {
    scene = scene_shown(textureLoad(water_scene, vec2<i32>(clamp(floor(hit.xy * size), vec2<f32>(0.0), size - 1.0)), 0).rgb);
    share = screen_share *
      (1.0 - saturate((length(vec3<f32>(position.xy, hit.z)) * lighting.fog.y + lighting.fog.x) * 1.4));
  }

  // Distance along the view at which the mirror shows the ray's hit on the screen, -1 where there is none.
  let travelled: f32 = distance(view_point(hit.xy, hit.z), position);
  var met_distance: f32 = select(-1.0, mirrored_distance(position, travelled), screen_share > 0.0);

  // The scene pass traces the ray on its turn when the screen does not fully answer, and writes the hit over the sky.
  //
  // Off its turn, or when the list is full, the pixel holds last frame's reflection. Water without a history (newly in
  // view, or at a fast turn's edge) takes its fresh neighbours' instead, since tracing it out of turn would overflow
  // the list. When every pixel traces every frame, each writes its own record instead.
  if (screen_share < 1.0 && is_traced) {
    let pixel: vec2<f32> = floor(in.clip.xy);
    let answer: vec4<f32> = vec4<f32>(scene, met_distance);

    if (refractive.fully_traced != 0u) {
      write_water_ray(vec2<u32>(pixel), flat_reflected, answer, share);
    } else if (!(is_water_trace_turn(pixel, water_trace_interleave(in.world, normal, trace_request_wait())) &&
      request_water_trace(pixel, in.world, normal, flat_reflected, -position.z, answer, share))) {
      met_distance = WATER_HELD;
    }
  } else if (refractive.fully_traced != 0u) {
    // Every drawn pixel writes a record each frame, so none read is out of date.
    write_no_water_ray(vec2<u32>(floor(in.clip.xy)));
  }

  return vec4<f32>(mix(sky, scene, share), met_distance);
}

// Range and mean of the fresh reflections (traced, or answered by the screen) around a pixel, their mean distance, with
// the sky's for a ray that met nothing, and whether there are any.
struct FreshBounds {
  low: vec3<f32>,
  high: vec3<f32>,
  mean: vec3<f32>,
  distance: f32,
  is_found: bool,
};

fn fresh_bounds(pixel: vec2<i32>) -> FreshBounds {
  let last: vec2<i32> = vec2<i32>(textureDimensions(water_current)) - 1;
  var bounds: FreshBounds = FreshBounds(vec3<f32>(1e9), vec3<f32>(-1e9), vec3<f32>(0.0), 0.0, false);
  var count: f32 = 0.0;

  for (var y: i32 = -FRESH_WINDOW; y <= FRESH_WINDOW; y++) {
    for (var x: i32 = -FRESH_WINDOW; x <= FRESH_WINDOW; x++) {
      let fresh: vec4<f32> = textureLoad(water_current, clamp(pixel + vec2<i32>(x, y), vec2<i32>(0), last), 0);

      if (fresh.a != 0.0 && fresh.a != WATER_HELD) {
        bounds.low = min(bounds.low, fresh.rgb);
        bounds.high = max(bounds.high, fresh.rgb);
        bounds.mean += fresh.rgb;
        bounds.distance += select(fresh.a, SKY_DISTANCE, fresh.a <= 0.0);
        count += 1.0;
      }
    }
  }

  bounds.is_found = count > 0.0;
  bounds.mean /= max(count, 1.0);
  bounds.distance /= max(count, 1.0);

  return bounds;
}

// Returns a pixel's history offset this frame, 0 to 1 on each axis.
//
// It hashes the pixel and the trace's frame as integers; a clock in seconds would lose precision and step by more than
// a pixel late in its period.
fn resolve_jitter(pixel: vec2<u32>) -> vec2<f32> {
  return vec2<f32>(pcg3d(vec3<u32>(pixel, refractive.trace_frame)).xy >> vec2<u32>(8u)) / 16777216.0;
}

// Accumulates this frame's reflection, traced hits included, over the previous frames, and keeps its distance for the
// next frame's held pixels.
//
// The history is read where the reflected point stood on the last frame's screen: as far along the view as the ray's
// hit, at the sky, or for a held pixel at the distance the history holds.
@fragment
fn fs_water_resolve(in: WaterVarying) -> @location(0) vec4<f32> {
  let position: vec3<f32> = (camera.view * vec4<f32>(in.world, 1.0)).xyz;
  let fog: f32 = select(0.0, fog_amount(lighting, position), lighting.params.y > 0.5);

  if (fog >= 1.0 || in.clip.z < textureLoad(nearest_water, vec2<i32>(in.clip.xy), 0)) {
    discard;
  }

  let size: vec2<f32> = camera.viewport.xy;
  let uv: vec2<f32> = (floor(in.clip.xy) + 0.5) / size;
  let eye: vec3<f32> = normalize(position);
  let current: vec4<f32> = textureLoad(water_current, vec2<i32>(in.clip.xy), 0);
  let reflection: vec3<f32> = current.rgb;
  let is_held: bool = current.a == WATER_HELD;
  let met_distance: f32 = select(current.a, -1.0, is_held);
  let previous: vec2<f32> = select(previous_place(uv, eye, met_distance), held_place(uv, eye), is_held);
  let moved: vec2<f32> = uv - previous;
  let is_off: bool = is_off_screen(previous);
  // A pixel on its turn brings one fresh ray for all its turns, so it keeps as much history as that many frames would.
  // The list's wait is not read here, so a stretched turn keeps a little less.
  let turns: u32 = water_trace_interleave(in.world, normalize(in.normal), 1u);
  let frames: f32 = select(1.0, f32(turns),
    refractive.trace_distance > 0.0 && is_water_trace_turn(floor(in.clip.xy), turns));
  let kept: f32 =
    pow(saturate(REFLECTION_HISTORY - select(0.0, REFLECTION_SKY_HISTORY, met_distance <= 0.0) - f32(is_off)), frames) *
    refractive.history;
  let jitter: vec2<f32> = (resolve_jitter(vec2<u32>(in.clip.xy)) * 2.0 - 1.0) / size * 0.25;
  // The history is read from water texels only (`read_water_reflection`), since a linear read beside a reed or a pipe
  // would mix in black.
  let history_read: vec4<f32> = read_water_reflection(reflection_history, previous + jitter);
  // The history is clamped to what the fresh pixels around it show, so a reflection that moves onto a pixel appears at
  // once.
  let bounds: FreshBounds = fresh_bounds(vec2<i32>(in.clip.xy));
  let history: vec3<f32> =
    select(history_read.rgb, clamp(history_read.rgb, bounds.low, bounds.high), bounds.is_found);
  // Whether the last frame drew water there; newly seen water keeps no history.
  let is_history: f32 = f32(history_read.w > 0.0 && !is_off);
  let settled: f32 = saturate(1.0 - length(moved * size) / HISTORY_MOTION);

  // A held pixel keeps its whole history where it has one, and otherwise takes its fresh neighbours' mean. With
  // neither, it shows the sky but stores a distance of 0, so its next ray's answer appears at once instead of fading
  // in.
  let weight: f32 = select(kept * is_history * settled, is_history * refractive.history, is_held);
  let is_unheld: bool = is_held && weight < 0.5;
  let shown: vec3<f32> = select(mix(reflection, history, weight), bounds.mean, is_unheld && bounds.is_found);
  var kept_distance: f32 = select(select(met_distance, SKY_DISTANCE, met_distance <= 0.0), history_distance(previous),
    is_held);

  kept_distance = select(kept_distance, select(0.0, bounds.distance, bounds.is_found), is_unheld);

  return vec4<f32>(shown, min(kept_distance, SKY_DISTANCE));
}

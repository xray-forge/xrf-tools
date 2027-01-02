#import "common/depth_plane"
#import "common/camera"
#import "common/scene_light"
#import "common/display_transform"
#import "common/octahedral"
#import "common/fullscreen"
#import "common/lighting"
#import "common/fog_colour"
#import "common/image_based_lighting"
#import "common/occlusion"
#import "common/reflection_trace"
#import "common/reflection_end"
#import "common/trace_requests"
#import "common/noise"
#import "common/denoiser_tiles"

// Stochastic screen-space reflections of the frame's surfaces, traced at one pixel per `ratio` by `ratio` of the frame:
// 1. A ray leaves in a direction drawn from the surface's GGX lobe by blue noise that turns every frame.
// 2. It walks the frame's nearest depth pyramid (`common/reflection_trace`), which holds every opaque kind.
// 3. The hit is lit as the frame shows it, fading towards the screen's edges and the traced distance.
// 4. The denoiser reprojects, averages at an eighth of the size, filters across the surface and blends over time.
//
// A puddle's ray leaves from its water's height. A ray passes behind a tuft's billboards as behind a wire, while the
// trees' leaves block it. A miss takes the sky or the environment that `image_based_lighting` reflects.
//
// The last frame's reflection is reprojected by the reflected point or by the surface, and clipped to the
// neighbourhood. Combine fades the result into the prefiltered sky by roughness. Every stage marks an untraced pixel
// with a negative alpha.

// The G-buffer, its light, specular and occlusion, the material table, the lighting and settings, the nearest depth
// pyramid, blue noise, the earlier stages, and the last frame's reflection, surface and held distance.
#import "generated/frame/reflections"

// The sky's cubes, for rays that meet nothing.
#import "generated/common/sky"

// Outputs of the trace as a compute pass under ray budgets, with the tiles it lists for the denoiser.
#import "generated/frame/reflection_trace_out"

// The tiles that the denoiser's stages draw over (`common/denoiser_tiles`).
#import "generated/frame/denoiser_tiles"

// Roughness below which a surface is a mirror, whose ray never changes and which keeps no history. It is below that of
// a puddle's water at rest, which keeps a few frames.
const MIRROR_ROUGHNESS: f32 = 0.01;
// Frames of history of a near-mirror, enough to steady its reflection without lagging a moving camera.
const MIRROR_FRAMES: f32 = 4.0;
// Share of the roughness's mip at which a missed ray reads the prefiltered sky. The lobe's spread and the denoiser
// supply the rest of the blur.
const MISS_BLUR: f32 = 0.5;
// Cosine between the ray and the hit surface's normal at which the hit is wholly a back face. It fades from zero, since
// the normal found from depth leans at an edge.
const BACK_FACING: f32 = 0.2;
// Share of the screen over which a hit fades towards the edges.
const EDGE_FADE: f32 = 0.05;
// Length given to a ray that met nothing, so its reflection reprojects as the distant sky.
const MISSED_LENGTH: f32 = 1e4;
// Offset of a scene ray from its surface in metres, and the offset added per metre of distance, so it clears the
// triangles that the G-buffer's depth deviates from.
const TRACED_BIAS: vec2<f32> = vec2<f32>(0.02, 0.002);
const UNTRACED: vec4<f32> = vec4<f32>(0.0, 0.0, 0.0, -1.0);
// Roughness range over which a ray's crossings fall to `ROUGH_CROSSINGS` of the quality's, as a blurred reflection
// needs no finer walk.
const ROUGH_BUDGET: vec2<f32> = vec2<f32>(0.15, 0.45);
const ROUGH_CROSSINGS: f32 = 0.5;
// Share of the reflected light shown by a pixel's specular below which its reflection is dim, and frame pixels of
// motion since the last frame below which its surface is still. A still, dim reflection takes a scene trace once in
// `DIM_TURNS` of the quality's turns and holds its history between, which stays true only while the view stands still.
const DIM_SHARE: f32 = 0.15;
const DIM_STILL: f32 = 2.0;
const DIM_TURNS: u32 = 4u;

// Denoiser settings: the neighbourhood's radius and falloff, the weight of luminance in the average, how the radiance,
// variance and normal stop the filter, the disocclusion's weights and least trust, the similarity a reprojected normal
// needs to use the reflected point, how far the surface's history may stray from the neighbourhood, the most frames
// held, and the width of the history's clip.
const NEIGHBOURHOOD_RADIUS: i32 = 2;
const GAUSSIAN_K: f32 = 3.0;
const AVERAGE_LUMINANCE_WEIGHT: f32 = 0.3;
const RADIANCE_WEIGHT_BIAS: f32 = 0.6;
const RADIANCE_WEIGHT_VARIANCE: f32 = 0.1;
const PREFILTER_VARIANCE_WEIGHT: f32 = 4.4;
const PREFILTER_VARIANCE_BIAS: f32 = 0.1;
const PREFILTER_NORMAL_SIGMA: f32 = 512.0;
// Share of the distance a tap may be off the pixel's plane, which passes flat ground whole at any angle.
const PREFILTER_PLANE: f32 = 0.02;
const DISOCCLUSION_NORMAL_WEIGHT: f32 = 1.4;
// Stricter than the reference's 1 for the surface's history, since a static world's reprojection has no motion vector
// noise. The reflected point's history, matched by its virtual distance, keeps the reference's.
const DISOCCLUSION_DEPTH_WEIGHT: f32 = 4.0;
const DISOCCLUSION_HIT_WEIGHT: f32 = 1.0;
const DISOCCLUSION_THRESHOLD: f32 = 0.9;
const REPROJECTION_NORMAL_SIMILARITY: f32 = 0.9999;
// Limits for holding the last frame's reflection off a pixel's turn to trace: the surface's difference in distance, as
// a share of it, and the least cosine between the normals.
const HELD_DISTANCE: f32 = 0.1;
const HELD_NORMAL: f32 = 0.8;
// Difference in the share a puddle covers past which the last frame's reflection is another surface's
// (`is_same_puddle`).
const HELD_PUDDLE: f32 = 0.25;
// Least share of a puddle at which its water is a mirror, whose rays go nearly one way (`is_mirrored_sky`).
const MIRROR_PUDDLE: f32 = 0.5;
// Difference in the reflected length, as a share of it, within which the last frame's reflection is still the same one.
const HELD_LENGTH: f32 = 0.15;
const SURFACE_DISCARD_VARIANCE: f32 = 1.5;
const MOST_SAMPLES: f32 = 32.0;
const HISTORY_CLIP: f32 = 1.1;
// Roughness range over which a reflection with few frames of history blurs towards the average; a mirror does not.
const BLURRED_ROUGHNESS: vec2<f32> = vec2<f32>(0.02, 0.2);
// Up component from which the denoiser treats flat terrain's normal as level, so its bumps do not reject the history. A
// puddle is always level, whatever its rings do to its normal.
const LEVEL_UP: f32 = 0.98;
const RADIANCE_THRESHOLD: f32 = 0.0001;

// Taps of the prefilter: the first fifteen points of Halton(2, 3) over three pixels each way, without the centre.
const PREFILTER_TAPS: array<vec2<i32>, 15> = array<vec2<i32>, 15>(
  vec2<i32>(0, 1), vec2<i32>(-2, 1), vec2<i32>(2, -3), vec2<i32>(-3, 0), vec2<i32>(1, 2),
  vec2<i32>(-1, -2), vec2<i32>(3, 0), vec2<i32>(-3, 3), vec2<i32>(0, -3), vec2<i32>(-1, -1),
  vec2<i32>(2, 1), vec2<i32>(-2, -2), vec2<i32>(1, 0), vec2<i32>(0, 2), vec2<i32>(3, -1),
);

// Returns the frame's texel that a traced pixel stands for this frame: the first of its block that is not a plant, from
// a cell that turns every frame.
fn traced_texel(pixel: vec2<f32>) -> vec2<i32> {
  return reflection_texel(material_target, depth_target, pixel, reflection.ratio, reflection.frame);
}

// Converts a view space direction to world space.
fn world_direction(direction: vec3<f32>) -> vec3<f32> {
  return normalize((transpose(camera.view) * vec4<f32>(direction, 0.0)).xyz);
}

// Converts a view space point to its offset from the camera in world axes, in metres.
fn world_offset(position: vec3<f32>) -> vec3<f32> {
  return (transpose(camera.view) * vec4<f32>(position, 0.0)).xyz;
}

// Returns whether a pixel that the screen leaves unanswered traces the level's geometry this frame: once in
// `trace_interleave` frames, times `scale`, times the list's wait when its rays overrun it. Each pixel has its own turn
// (`trace_turn_of`), so a held pixel has traced neighbours to be clipped to; tiles turning together would show as a
// checkerboard in motion. Under ray budgets each quad has its own turn (`is_on_quad_trace_turn`).
fn is_trace_turn(pixel: vec2<f32>, scale: u32) -> bool {
  let turns: u32 = max(reflection.trace_interleave, 1u) * scale * trace_request_wait();

  if (quad_scale > 0u) {
    return is_on_quad_trace_turn(vec2<u32>(pixel), turns, reflection.frame);
  }

  return is_on_trace_turn(vec2<u32>(pixel), turns, reflection.frame);
}

// Returns whether a puddle covered as much of the last frame's surface, whose `held` texel is given, as of one it
// covers by `puddle`. A shore lies level with its puddle, so neither the distance nor the normal tells them apart, and
// its dim reflection would trail over the water.
fn is_same_puddle(held: vec4<f32>, puddle: f32) -> bool {
  return abs(held.w - puddle) <= HELD_PUDDLE;
}

// Returns whether a held reflection of the length `reach` is the sky in the water of a puddle that covers `puddle` of
// its surface. Its pixel takes this frame's sky, exact at every pixel, instead of the held colour, which smears over
// many frames and drags along what lay beside it.
//
// Any rougher surface keeps the held colour. It averages many rays, those that met nothing among them, so taking the
// sky for the last ray alone would count the sky twice.
fn is_mirrored_sky(reach: f32, puddle: f32) -> bool {
  return reach > 0.5 * MISSED_LENGTH && puddle >= MIRROR_PUDDLE;
}

// Returns the last frame's reflection for a pixel off its turn to trace, with the reflected length in `w`, or a
// negative `w` where there is none and the pixel must trace. The surface there must match within `HELD_DISTANCE` and
// `HELD_NORMAL`, looser than the reprojection's match, since the traced texel of a block moves every frame.
//
// It is read where the reflected point stood, and only if the same surface reflected something about as far there
// (`held_reflection`); otherwise a reflection that the view moved off the pixel would stay as a ghost.
fn held_radiance(texel: vec2<i32>) -> vec4<f32> {
  let none: vec4<f32> = vec4<f32>(0.0, 0.0, 0.0, -1.0);

  if (reflection.is_traced < 0.5 || reflection.has_history < 0.5) {
    return none;
  }

  let surface: TracedSurface = traced_geometry(texel);
  let surface_uv: vec2<f32> = previous_uv(surface.world);

  if (any(surface_uv <= vec2<f32>(0.0)) || any(surface_uv >= vec2<f32>(1.0))) {
    return none;
  }

  let held: vec4<f32> = held_at(surface_uv);
  let length_held: f32 = held.z - held.x;
  let puddle: f32 = load_frame_target(wet_surface, texel).g;
  let is_same: bool = abs(held.x - surface.distance) <= surface.distance * HELD_DISTANCE &&
    is_same_puddle(held, puddle) &&
    dot(normalize(history_surface_at(surface_uv).xyz + 1e-6), surface.normal) >= HELD_NORMAL;

  if (!is_same || length_held <= 0.0) {
    return none;
  }

  let toward: vec3<f32> = surface.world - camera.position.xyz;
  let first: vec4<f32> = held_reflection(toward, length_held, puddle);

  // The point was off the last frame's screen: use the surface's own reflection.
  if (first.w == 0.0) {
    return vec4<f32>(history_radiance_at(surface_uv).rgb, length_held);
  }

  if (first.w > 0.0) {
    return first;
  }

  // Try again with the length found there, such as the sky around a reflection that moved away.
  let second: vec4<f32> = held_reflection(toward, -first.w, puddle);

  return select(none, second, second.w > 0.0);
}

// Returns what the last frame reflected at the point `reach` past the surface `toward` the pixel, with `reach` in `w`,
// if its length there is within `HELD_LENGTH` of `reach`. Otherwise `w` is the length found there, negated, or zero
// where the point was off the screen. Where a surface with more or less of a puddle than `puddle` stood, `w` is
// `reach` negated, so that a second look finds the same and gives up.
fn held_reflection(toward: vec3<f32>, reach: f32, puddle: f32) -> vec4<f32> {
  let hit_uv: vec2<f32> = previous_uv(camera.position.xyz + normalize(toward) * (length(toward) + reach));

  if (any(hit_uv <= vec2<f32>(0.0)) || any(hit_uv >= vec2<f32>(1.0))) {
    return vec4<f32>(0.0);
  }

  let there: vec4<f32> = held_at(hit_uv);

  if (!is_same_puddle(there, puddle)) {
    return vec4<f32>(0.0, 0.0, 0.0, -reach);
  }

  let length_there: f32 = there.z - there.x;

  if (abs(length_there - reach) > reach * HELD_LENGTH) {
    return vec4<f32>(0.0, 0.0, 0.0, -max(length_there, 1e-3));
  }

  return vec4<f32>(history_radiance_at(hit_uv).rgb, reach);
}

// Builds a pixel's ray for the scene pass, offset from the surface, as long as the reflections' distance, and widening
// by the traced pixel's angle and the surface's lobe.
fn scene_ray(pixel: vec2<f32>, position: vec3<f32>, normal: vec3<f32>, direction: vec3<f32>, roughness: f32)
  -> TraceRequest {
  let distance: f32 = -position.z;
  let origin: vec3<f32> = camera.position.xyz + world_offset(position) +
    world_direction(normal) * (TRACED_BIAS.x + distance * TRACED_BIAS.y);
  let pixel_angle: f32 = 2.0 * reflection.ratio / (camera.projection[1][1] * camera.viewport.y);
  var request: TraceRequest;

  request.origin = pack_trace_request_origin(origin);
  request.reach = pack2x16float(vec2<f32>(reflection.distance, 0.0));
  request.cone = pack2x16float(vec2<f32>(distance * pixel_angle, pixel_angle + roughness));
  request.toward = pack2x16snorm(octahedral_encode(world_direction(direction)));
  request.pixel = u32(pixel.x) | (u32(pixel.y) << 16u);

  return request;
}

// This invocation's ray for the scene pass, whether it leaves one, and the frame's texel it stands for.
var<private> scene_request: TraceRequest;
var<private> is_scene_requested: bool = false;
var<private> scene_texel: vec2<i32>;
// Mask of the quad's corners that share the pixel's answer under ray budgets, carried by its request.
var<private> scene_mates: u32 = 0u;
// Scale of the quad's scene turns under ray budgets (`is_trace_turn`): 1, or `DIM_TURNS` where every pixel it traces is
// still and dim. Zero where the pixel traces alone.
var<private> quad_scale: u32 = 0u;

// Lists the pixel's ray for the scene pass with the screen's answer, its colour weighted by `share` and its length, and
// the reason `hit_end` to write on a hit. Returns whether the list took it.
fn request_scene(answer: vec4<f32>, share: f32, hit_end: u32) -> bool {
  var request: TraceRequest = scene_request;

  request.screen = trace_request_screen(answer.rgb, share);
  request.reach = pack2x16float(vec2<f32>(unpack2x16float(request.reach).x, answer.w));
  request.hit_end = hit_end | (scene_mates << TRACE_REQUEST_MATES_SHIFT);

  return list_trace_request(request);
}

// Returns the trace's output for a pixel, the screen's `answer` over `fallback` by its `share`, and lists the pixel's
// scene ray if it leaves one, with the reason `hit_end` for a hit. The length is the answer's where its share is over
// half. If the list is full, the last frame's reflection replaces the fallback where it holds, but for the sky in a
// puddle.
fn answer_trace(fallback: vec4<f32>, answer: vec4<f32>, share: f32, end: u32, hit_end: u32) -> TraceTargets {
  var behind: vec4<f32> = fallback;
  var reason: u32 = end;

  if (is_scene_requested && !request_scene(answer, share, hit_end)) {
    let held: vec4<f32> = held_radiance(scene_texel);
    let puddle: f32 = load_frame_target(wet_surface, scene_texel).g;

    if (held.w >= 0.0 && !is_mirrored_sky(held.w, puddle)) {
      behind = held;
      reason = select(end, END_HELD, share <= 0.5);
    }
  }

  return trace_targets(vec4<f32>(mix(behind.rgb, answer.rgb, share), select(behind.w, answer.w, share > 0.5)), reason);
}

// Returns two uniform numbers for a pixel: the blue noise there and half a tile away, turned every frame.
fn pixel_numbers(pixel: vec2<f32>) -> vec2<f32> {
  let size: vec2<u32> = textureDimensions(blue_noise);
  let at: vec2<u32> = vec2<u32>(pixel) % size;
  let noise: vec2<f32> = vec2<f32>(
    textureLoad(blue_noise, at, 0).r,
    textureLoad(blue_noise, (at + size / 2u) % size, 0).r,
  );

  return fract(noise + vec2<f32>(reflection.noise_x, reflection.noise_y));
}

// Returns the light of a hit relit from its G-buffer as in combine, with `image_based_lighting`, its occlusion and the
// specular that the shared BRDF keeps apart. It is the fallback where the last frame did not show the point, and has no
// water, glass or particles.
fn relit_radiance(texel: vec2<i32>) -> vec3<f32> {
  let depth: f32 = textureLoad(depth_target, texel, 0);
  let stored: vec4<f32> = textureLoad(albedo_target, texel, 0);
  let albedo: vec4<f32> = vec4<f32>(authored_colour(stored.rgb), stored.a);
  let light: vec4<f32> = textureLoad(light_target, texel, 0);
  let material: vec4<f32> = textureLoad(material_target, texel, 0);
  let normal: vec3<f32> = octahedral_decode(textureLoad(normal_target, texel, 0).xy);
  let position: vec3<f32> = camera_view_position(vec2<f32>(texel) + 0.5, depth);
  let searched: vec2<i32> = min(texel / 2, vec2<i32>(textureDimensions(occlusion_target)) - 1);
  let shown: f32 = select(1.0, textureLoad(occlusion_target, searched, 0).x, lighting.params.w > 0.5);
  let visible: f32 = received_occlusion(shown, material.a, lighting.flora.w);
  let bounced: vec3<f32> = bounced_occlusion(visible, albedo.rgb, lighting.params.x);
  let occlusion: f32 = mix(1.0, material.x, camera.switches.z);

  let shaded: vec3<f32> = image_based_lighting(lighting, material_lut, lut_sampler, sky_environment_0,
    sky_environment_1, sky_clamp, albedo, light, world_direction(normal), world_direction(normalize(position)),
    material.z, occlusion, bounced);

  if (!is_brdf_shared(lighting)) {
    return shaded;
  }

  let water: WaterFilm = water_film(load_frame_target(wet_surface, texel), load_frame_target(wet_reach, texel),
    lighting.reflection_cut.w);

  return shaded + textureLoad(specular_target, texel, 0).rgb * water.strength;
}


// Returns the light the last frame showed at a hit, with 1 in `w`. The point is projected by that frame's jittered
// camera, moved back by its sway in the motion target, and accepted where the depth agrees within a share of the
// distance. The tonemap is undone at that frame's scale and its fog removed. Zero where the point was off the screen,
// hidden or lost in fog, or where no frame is kept yet.
fn remembered_radiance(texel: vec2<i32>, hit: vec3<f32>) -> vec4<f32> {
  if (reflection.has_source < 0.5) {
    return vec4<f32>(0.0);
  }

  let size: vec2<f32> = camera.viewport.xy;
  let uv: vec2<f32> = (vec2<f32>(texel) + 0.5) / size;
  let depth: f32 = textureLoad(nearest_depth, texel, 0).x;
  let world: vec3<f32> = camera_unproject(vec2<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0), depth);
  let previous: vec4<f32> = camera.view_projection_previous * vec4<f32>(world, 1.0);

  if (previous.w <= 0.0) {
    return vec4<f32>(0.0);
  }

  let sway: vec2<f32> = textureLoad(motion_target, texel, 0).xy - camera_motion(world, world);
  let kept_uv: vec2<f32> = (previous.xy / previous.w) * vec2<f32>(0.5, -0.5) + 0.5 - sway;

  if (any(kept_uv < vec2<f32>(0.0)) || any(kept_uv > vec2<f32>(1.0))) {
    return vec4<f32>(0.0);
  }

  let kept_texel: vec2<i32> = clamp(vec2<i32>(kept_uv * size), vec2<i32>(0), vec2<i32>(size) - 1);
  let kept: f32 = textureLoad(source_depth, kept_texel, 0);

  if (kept <= 0.0) {
    return vec4<f32>(0.0);
  }

  // Distance from the perspective's depth terms, which the jitter does not change.
  let kept_distance: f32 = camera.projection[3][2] / (kept + camera.projection[2][2]);

  if (abs(kept_distance - previous.w) > SOURCE_DEPTH_TOLERANCE * previous.w) {
    return vec4<f32>(0.0);
  }

  let fog: f32 = fog_amount_at(lighting, hit, world.y);

  if (fog > SOURCE_FOG_LIMIT) {
    return vec4<f32>(0.0);
  }

  let scale: f32 = previous_scale(lighting, exposure);
  let shown: vec3<f32> = scene_light(textureSampleLevel(source_scene, history_sampler, kept_uv, 0.0).rgb, scale);
  let fog_seen: vec3<f32> = fog_for_display(lighting, fog_color_at(lighting, hit, world_direction(hit), world.y));

  return vec4<f32>(source_unfogged(shown, fog, fog_seen), 1.0);
}

// Returns the light of the sky the last frame showed in a world direction, with 1 in `w`, read where its depth holds
// sky or ground lost in fog. The picture is converted back from the frame's display, since the cube's sky is light
// under every display (`sky_radiance`), and the tonemap undone at that frame's scale. Zero off the screen, behind
// something nearer, or where no frame is kept.
fn remembered_sky(direction: vec3<f32>) -> vec4<f32> {
  if (reflection.has_source < 0.5) {
    return vec4<f32>(0.0);
  }

  let previous: vec4<f32> = camera.view_projection_previous * vec4<f32>(direction, 0.0);

  if (previous.w <= 0.0) {
    return vec4<f32>(0.0);
  }

  let kept_uv: vec2<f32> = (previous.xy / previous.w) * vec2<f32>(0.5, -0.5) + 0.5;

  if (any(kept_uv < vec2<f32>(0.0)) || any(kept_uv > vec2<f32>(1.0))) {
    return vec4<f32>(0.0);
  }

  let size: vec2<f32> = camera.viewport.xy;
  let kept_texel: vec2<i32> = clamp(vec2<i32>(kept_uv * size), vec2<i32>(0), vec2<i32>(size) - 1);
  let kept: f32 = textureLoad(source_depth, kept_texel, 0);

  if (kept > 0.0 && path_fog(lighting, camera.projection[3][2] / (kept + camera.projection[2][2])) < SOURCE_FOG_LIMIT) {
    return vec4<f32>(0.0);
  }

  let scale: f32 = previous_scale(lighting, exposure);
  let entered: vec3<f32> = scene_shown(textureSampleLevel(source_scene, history_sampler, kept_uv, 0.0).rgb);

  return vec4<f32>(sky_as_light(picture_from_display(entered, lighting.display), scale, lighting.reflections.w,
    is_light_linear()), 1.0);
}

// Returns the light of a hit seen from the reflecting surface: the last frame's, with 1 in `w`, or its G-buffer relit.
// It is fogged along the ray and its luminance clamped to `RADIANCE_LIMIT`, so a lamp's glass or a sunlit highlight
// does not flare.
fn met_radiance(texel: vec2<i32>, hit: vec3<f32>, origin: vec3<f32>) -> vec4<f32> {
  let remembered: vec4<f32> = remembered_radiance(texel, hit);
  var lit: vec3<f32>;

  if (remembered.w > 0.5) {
    lit = remembered.rgb;
  } else {
    lit = relit_radiance(texel);
  }

  let fogged: vec3<f32> = fog_mixed(lighting, lit, fog_light(lighting, world_direction(hit - origin)),
    path_fog(lighting, length(hit - origin)));

  return vec4<f32>(fogged * min(1.0, RADIANCE_LIMIT / traced_luminance(fogged)), remembered.w);
}

// Returns the frame's texel under a walk's screen position, clamped so that the closed edge 1 is the last texel.
fn walk_texel(position: vec2<f32>) -> vec2<i32> {
  return clamp(vec2<i32>(position * camera.viewport.xy), vec2<i32>(0), vec2<i32>(camera.viewport.xy) - 1);
}

// Returns the view space point of the walked depth at a texel, clamped to the frame, with 1 in `w` where something is
// drawn.
fn shown_point(texel: vec2<i32>) -> vec4<f32> {
  let held: vec2<i32> = clamp(texel, vec2<i32>(0), vec2<i32>(camera.viewport.xy) - 1);
  let depth: f32 = textureLoad(nearest_depth, held, 0).x;

  return vec4<f32>(camera_view_position(vec2<f32>(held) + 0.5, max(depth, 1e-7)), select(0.0, 1.0, depth > 0.0));
}

// Returns the view space normal at a texel from the depth around it, towards the camera, using the nearer neighbour on
// each axis so an edge does not lean it. The G-buffer's normal is bumped by tens of degrees, which would speckle a
// facing test.
fn depth_normal(texel: vec2<i32>, point: vec3<f32>) -> vec3<f32> {
  return surface_normal(
    point,
    shown_point(texel - vec2<i32>(1, 0)),
    shown_point(texel + vec2<i32>(1, 0)),
    shown_point(texel - vec2<i32>(0, 1)),
    shown_point(texel + vec2<i32>(0, 1)),
  );
}

// Returns the confidence of a ray's hit, zero off the screen or on the sky. It fades with the depth behind the surface
// as a share of the thickness, on a back face, towards the screen's edges and out to the traced distance.
fn hit_confidence(walk: RayWalk, origin: vec3<f32>, reach: f32) -> f32 {
  let size: vec2<f32> = camera.viewport.xy;
  let hit: vec3<f32> = walk.position;

  if (any(hit.xy < vec2<f32>(0.0)) || any(hit.xy > vec2<f32>(1.0))) {
    return 0.0;
  }

  let texel: vec2<i32> = walk_texel(hit.xy);
  let surface: f32 = textureLoad(nearest_depth, texel, 0).x;

  if (surface <= 0.0) {
    return 0.0;
  }

  let met: vec3<f32> = ray_view_point(hit);
  let direction: vec3<f32> = normalize(met - origin);
  let facing: f32 = dot(depth_normal(texel, met), direction);
  let thick: f32 = 1.0 - smoothstep(0.0, reach, walk.behind);
  let edges: vec2<f32> = smoothstep(vec2<f32>(0.0), vec2<f32>(EDGE_FADE * size.y / size.x, EDGE_FADE), hit.xy) *
    (1.0 - smoothstep(1.0 - vec2<f32>(EDGE_FADE * size.y / size.x, EDGE_FADE), vec2<f32>(1.0), hit.xy));
  let far: f32 = 1.0 - smoothstep(reflection.distance * 0.75, reflection.distance, length(met - origin));

  return thick * thick * (1.0 - smoothstep(0.0, BACK_FACING, facing)) * edges.x * edges.y * far;
}

// Returns the mean normal of a traced pixel's block. A puddle's rain rings are finer than the blocks, so one texel's
// normal would alias.
fn block_normal(pixel: vec2<f32>) -> vec3<f32> {
  let last: vec2<i32> = vec2<i32>(camera.viewport.xy) - 1;
  let first: vec2<i32> = min(vec2<i32>(pixel * reflection.ratio), last);
  let side: i32 = i32(reflection.ratio);
  var sum: vec3<f32> = vec3<f32>(0.0);

  for (var y: i32 = 0; y < side; y++) {
    for (var x: i32 = 0; x < side; x++) {
      sum += octahedral_decode(textureLoad(normal_target, min(first + vec2<i32>(x, y), last), 0).xy);
    }
  }

  return normalize(sum);
}

// Output of the trace: the reflected light with the ray's length in alpha, and how the ray ended.
struct TraceTargets {
  @location(0) traced: vec4<f32>,
  @location(1) end: f32,
};

fn trace_targets(traced: vec4<f32>, end: u32) -> TraceTargets {
  return TraceTargets(traced, reflection_end_value(end));
}

// Start of a traced pixel's ray: its frame texel, roughness, normal (a puddle's is its block's), view space point (a
// puddle's is its water's), view direction to the point, cosine to the view, and the share of the reflected light its
// specular shows; or the reason nothing is traced.
struct TraceStart {
  is_traced: bool,
  end: u32,
  texel: vec2<i32>,
  roughness: f32,
  normal: vec3<f32>,
  position: vec3<f32>,
  toward: vec3<f32>,
  facing: f32,
  shown: f32,
  is_puddle: bool,
};

// Returns the start of an untraced pixel, with the reason `end`.
fn untraced_start(end: u32) -> TraceStart {
  var start: TraceStart;

  start.is_traced = false;
  start.end = end;

  return start;
}

// Finds the surface a traced pixel's ray leaves. Nothing is traced at the sky, a plant, a surface over the roughness
// limit or one whose reflection combine would hardly show.
fn trace_start(pixel: vec2<f32>) -> TraceStart {
  let texel: vec2<i32> = traced_texel(pixel);
  let depth: f32 = textureLoad(depth_target, texel, 0);

  if (depth <= 0.0) {
    return untraced_start(END_UNTRACED);
  }

  let material: vec4<f32> = textureLoad(material_target, texel, 0);

  // Grass and leaves reflect the environment through `image_based_lighting`.
  if (has_gbuffer_flag(material.a, GBUFFER_FLAG_PLANT)) {
    return untraced_start(END_UNTRACED);
  }

  let wet: vec4<f32> = load_frame_target(wet_surface, texel);
  let surface: SurfaceMaterial = material_at(texel);
  let roughness: f32 = surface.roughness;

  // Over the limit, combine reads the prefiltered sky alone.
  if (roughness > lighting.reflection_cut.y) {
    return untraced_start(END_ROUGH);
  }

  let is_puddle: bool = wet.g > PUDDLE_LEAST;
  var normal: vec3<f32>;

  if (is_puddle && reflection.ratio > 1.0) {
    normal = block_normal(pixel);
  } else {
    normal = octahedral_decode(textureLoad(normal_target, texel, 0).xy);
  }

  // A puddle's ray leaves its water, which stands above the ground in the depth.
  let position: vec3<f32> = camera_view_position(vec2<f32>(texel) + 0.5, depth) + normal * wet.b;
  let toward: vec3<f32> = normalize(position);
  let facing: f32 = dot(normal, -toward);
  let brdf: vec3<f32> = reflected_share(surface, facing) * reflection.intensity;

  let shown: f32 = max(max(brdf.r, brdf.g), brdf.b);

  // Trace only what combine shows enough of (`ReflectionUniform::trace_floor`): by default on a dry level, what
  // reflects more than a dielectric's 4%.
  if (shown <= reflection.trace_floor) {
    return untraced_start(END_UNTRACED);
  }

  return TraceStart(true, END_UNTRACED, texel, roughness, normal, position, toward, facing, shown, is_puddle);
}

// Returns whether a pixel's reflection is dim and its surface has not moved on the screen, so its scene trace waits
// `DIM_TURNS` times as long.
fn is_still_dim(start: TraceStart) -> bool {
  let was: vec2<f32> = previous_uv(camera.position.xyz + world_offset(start.position)) * camera.viewport.xy;

  return start.shown < DIM_SHARE && length(was - (vec2<f32>(start.texel) + 0.5)) < DIM_STILL;
}

@fragment
fn fs_trace(in: FullscreenVarying) -> TraceTargets {
  return trace_pixel(floor(in.clip.xy));
}

// Traces a pixel: walks its ray over the nearest depth pyramid, lights the hit, takes the sky on a miss, and leaves the
// ray to the scene pass where the screen is not certain.
fn trace_pixel(pixel: vec2<f32>) -> TraceTargets {
  let start: TraceStart = trace_start(pixel);

  is_scene_requested = false;

  if (!start.is_traced) {
    return trace_targets(UNTRACED, start.end);
  }

  let texel: vec2<i32> = start.texel;
  let roughness: f32 = start.roughness;
  let normal: vec3<f32> = start.normal;
  let position: vec3<f32> = start.position;
  let toward: vec3<f32> = start.toward;
  let facing: f32 = start.facing;
  let shown: f32 = start.shown;
  let direction: vec3<f32> = reflected_direction(toward, normal, lobe_alpha(roughness), pixel_numbers(pixel));
  // Sky for a missed ray, prefiltered part way to the surface's roughness. Only the screen's occlusion dims it, since
  // the ray itself is clear to the screen's edge or its distance; the baked sky visibility is an ambient term, applied
  // by combine to the rough fallback.
  let searched: vec2<i32> = min(texel / 2, vec2<i32>(textureDimensions(occlusion_target)) - 1);
  let visible: f32 = select(1.0, textureLoad(occlusion_target, searched, 0).x, lighting.params.w > 0.5);
  let puddle: f32 = load_frame_target(wet_surface, texel).g;
  let seen_share: f32 = reflected_visibility(lighting, visible, puddle);
  let aimed: vec3<f32> = reflection_probe_direction(sky_prefiltered, sky_clamp, world_offset(position), world_direction(direction));
  var sky: vec3<f32> = prefiltered_sky(sky_prefiltered, sky_clamp, aimed, roughness * MISS_BLUR) *
    light_scale(lighting) * specular_occlusion(facing, seen_share, roughness);

  // Reach of the ray: the full distance, or just short of the near plane where it comes back towards the camera. Its
  // line on the screen is as long as its reach, so a shorter one would cut a puddle's reflection at a line that moves
  // with the camera.
  let near: f32 = camera.projection[3][2] / (1.0 + camera.projection[2][2]);
  let reach: f32 = select(reflection.distance, min(reflection.distance, (-position.z - near * 1.05) / direction.z),
    direction.z > 0.0);
  let origin: vec3<f32> = ray_screen_point(position);
  let toward_screen: vec3<f32> = ray_screen_point(position + direction * max(reach, 1e-3)) - origin;
  // A rough surface blurs its reflection, so half the crossings are enough.
  let budget: u32 = u32(f32(reflection.crossings) * mix(1.0, ROUGH_CROSSINGS, smoothstep(ROUGH_BUDGET.x, ROUGH_BUDGET.y,
    roughness)));
  // The walk goes on behind twigs and blades; a surface's ray takes a plant as a probable answer instead.
  let walk: RayWalk = ray_walk(nearest_depth, material_target, false, origin, toward_screen, max(budget, 8u),
    HIT_THICKNESS);
  let distance_met: f32 = -ray_view_point(walk.position).z;
  let thickness: f32 = HIT_THICKNESS.x + distance_met * HIT_THICKNESS.y;
  let confidence: f32 = select(0.0, hit_confidence(walk, position, thickness), walk.is_met);
  var end: u32 = walk.end;
  var missed_length: f32 = MISSED_LENGTH;

  // The level's geometry replaces the sky when the screen is not certain. The scene pass traces it on the pixel's turn
  // or when nothing is held; otherwise the last frame's reflection is reused, but for the sky in a puddle.
  if (confidence < 1.0 && reflection.is_traced > 0.5) {
    var held: vec4<f32> = vec4<f32>(0.0, 0.0, 0.0, -1.0);

    // Under ray budgets the whole quad shares one scale.
    let scale: u32 = select(select(1u, DIM_TURNS, is_still_dim(start)), quad_scale, quad_scale > 0u);

    if (!is_trace_turn(pixel, scale)) {
      held = held_radiance(texel);
    }

    if (held.w >= 0.0 && !is_mirrored_sky(held.w, puddle)) {
      sky = held.rgb;
      missed_length = held.w;
      end = END_HELD;
    } else if (held.w < 0.0) {
      scene_request = scene_ray(pixel, position, normal, direction, roughness);
      is_scene_requested = true;
      scene_texel = texel;
    }
  }

  // A ray that ends over the screen's own sky, or over ground lost in fog, reflects the sky the screen shows, whose
  // colour and fog are exact and finer than the cube's.
  if (end == END_FAR && all(walk.position.xy >= vec2<f32>(0.0)) && all(walk.position.xy <= vec2<f32>(1.0))) {
    let end_texel: vec2<i32> = walk_texel(walk.position.xy);
    let end_depth: f32 = textureLoad(depth_target, end_texel, 0);

    if (end_depth <= 0.0 || path_fog(lighting, camera.projection[3][2] / (end_depth + camera.projection[2][2])) >= SOURCE_FOG_LIMIT) {
      let seen: vec4<f32> = remembered_sky(world_direction(direction));

      if (seen.w > 0.5) {
        sky = seen.rgb * specular_occlusion(facing, seen_share, roughness);
        end = END_SKY;
      }
    }
  }

  // A ray that ends a little behind a surface probably met it; the further behind, the more of the sky it takes.
  if (walk.end == END_UNCERTAIN) {
    let behind_texel: vec2<i32> = walk_texel(walk.position.xy);
    let is_plant: bool = has_gbuffer_flag(textureLoad(material_target, behind_texel, 0).a, GBUFFER_FLAG_PLANT);
    let probable: f32 = probable_behind(walk.behind, thickness, distance_met, is_plant);

    if (probable > 0.0) {
      let shown: vec3<f32> = shown_point(behind_texel).xyz;
      let taken: vec4<f32> = met_radiance(behind_texel, shown, position);

      let probable_end: u32 = select(END_UNCERTAIN, END_PROBABLE, probable > 0.5) | select(END_RELIT, 0u, taken.w > 0.5);

      return answer_trace(vec4<f32>(sky, missed_length), vec4<f32>(taken.rgb, length(shown - position)), probable,
        probable_end, probable_end);
    }
  }

  if (confidence <= 0.0) {
    return answer_trace(vec4<f32>(sky, missed_length), vec4<f32>(0.0), 0.0,
      select(end, END_UNTRUSTED, walk.is_met && end != END_HELD), END_TRACED);
  }

  let hit: vec3<f32> = ray_view_point(walk.position);
  let met: vec4<f32> = met_radiance(walk_texel(walk.position.xy), hit, position);
  let length_met: f32 = length(hit - position);

  let met_end: u32 = walk.end | select(END_RELIT, 0u, met.w > 0.5);

  return answer_trace(vec4<f32>(sky, missed_length), vec4<f32>(met.rgb, length_met), confidence, met_end, met_end);
}

// Ray budgets choose how many pixels of a traced quad take a ray, like Battlefield V's tiles and AMD SSSR's quads: four
// for a puddle or a bright, sharp reflection, one for a dim or rough one, which the denoiser blurs anyway, and two
// between. A pixel left noisy by the last frame asks for twice as many, as SSSR adds rays where its variance stays
// high.
//
// An untraced pixel takes the answer of the quad's traced pixel with the most similar surface, as SSSR copies its rays,
// and shares the scene pass's hit too (`TRACE_REQUEST_MATES_SHIFT`). The traced pixels turn every frame, so the history
// gathers them all.
//
// Roughness below which a bright reflection is sharp, and above which any is blurred.
const SHARP_ROUGHNESS: f32 = 0.1;
const SHARED_ROUGHNESS: f32 = 0.3;
// Cosine to the view below which a surface is seen at a grazing angle, where its stretched reflection is never shared
// by four pixels.
const GRAZING_FACING: f32 = 0.25;
// Variance of the last frame's reflection above which a pixel asks for twice the rays.
const NOISY_VARIANCE: f32 = 0.05;
// Side in traced pixels of a workgroup's tile in the budgeted trace, one quad per invocation.
const BUDGET_TILE: u32 = 16u;

// Returns how many of its quad's four rays a traced pixel asks for.
fn ray_need(start: TraceStart, pixel: vec2<u32>) -> u32 {
  var rays: u32 = 2u;

  if (start.is_puddle || (start.roughness < SHARP_ROUGHNESS && start.shown >= DIM_SHARE)) {
    rays = 4u;
  } else if ((start.shown < DIM_SHARE || start.roughness > SHARED_ROUGHNESS) && start.facing >= GRAZING_FACING) {
    rays = 1u;
  }

  if (rays < 4u && reflection.has_history > 0.5) {
    let last: vec2<u32> = textureDimensions(history_radiance) - 1u;

    let held_scale: f32 = history_scale(lighting);

    if (textureLoad(history_radiance, min(pixel, last), 0).a * held_scale * held_scale > NOISY_VARIANCE) {
      rays *= 2u;
    }
  }

  return rays;
}

// Returns how similar two traced pixels' surfaces are: the cosine of their normals raised to the upsampling's power,
// over their difference in distance as a share of the first's.
fn surface_likeness(a: TraceStart, b: TraceStart) -> f32 {
  let difference: f32 = abs(a.position.z - b.position.z) / max(-a.position.z * PREFILTER_PLANE, 1e-3);

  return pow(saturate(dot(a.normal, b.normal)), UPSAMPLE_NORMAL_POWER) / (1.0 + difference * difference);
}

fn store_trace(pixel: vec2<u32>, written: TraceTargets) {
  textureStore(traced_out, pixel, written.traced);
  textureStore(ends_out, pixel, vec4<f32>(written.end, 0.0, 0.0, 0.0));
}

// Listed rays: the pixel's position in the tile, four bits per axis, then from bit 8 the mask of the quad's corners
// that share its answer, then `BUDGET_DIM_BIT` where the quad waits a still, dim reflection's turns.
var<workgroup> budget_rays: array<u32, 256>;
const BUDGET_DIM_BIT: u32 = 1u << 12u;
var<workgroup> budget_count: atomic<u32>;

// Traces under ray budgets, one tile of traced pixels per workgroup and one quad per invocation. Each quad finds how
// many rays its pixels ask for, writes its untraced pixels, assigns the pixels without a ray to the most similar traced
// ones, and lists its rays. The workgroup then walks the listed rays packed, so a quad with one ray leaves no lanes
// idle, and writes each answer to its pixel and those that share it.
//
// A tile of only sky is found by one read of the nearest depth pyramid and written untraced, without reading every
// texel of its blocks.
@compute @workgroup_size(64)
fn cs_trace_budgeted(@builtin(workgroup_id) group: vec3<u32>, @builtin(local_invocation_index) local: u32) {
  let size: vec2<u32> = textureDimensions(traced_out);
  let tile: vec2<u32> = group.xy * BUDGET_TILE;
  let place: vec2<u32> = vec2<u32>(local % (BUDGET_TILE / 2u), local / (BUDGET_TILE / 2u)) * 2u;

  if (is_sky_tile(nearest_depth, group.xy, BUDGET_TILE * u32(reflection.ratio))) {
    for (var corner: u32 = 0u; corner < 4u; corner++) {
      let pixel: vec2<u32> = tile + place + vec2<u32>(corner & 1u, corner >> 1u);

      if (all(pixel < size)) {
        store_trace(pixel, trace_targets(UNTRACED, END_UNTRACED));
      }
    }

    return;
  }

  if (local == 0u) {
    atomicStore(&budget_count, 0u);
  }

  workgroupBarrier();

  var starts: array<TraceStart, 4>;
  var needs: array<u32, 4> = array<u32, 4>(0u, 0u, 0u, 0u);
  var budget: u32 = 0u;
  // The quad waits the longer turns only if every pixel it traces is still and dim.
  var is_dim: bool = true;

  for (var corner: u32 = 0u; corner < 4u; corner++) {
    let pixel: vec2<u32> = tile + place + vec2<u32>(corner & 1u, corner >> 1u);

    starts[corner] = untraced_start(END_UNTRACED);

    if (any(pixel >= size)) {
      continue;
    }

    starts[corner] = trace_start(vec2<f32>(pixel));

    if (!starts[corner].is_traced) {
      store_trace(pixel, trace_targets(UNTRACED, starts[corner].end));
      continue;
    }

    needs[corner] = ray_need(starts[corner], pixel);
    budget = max(budget, needs[corner]);
    is_dim = is_dim && is_still_dim(starts[corner]);
  }

  // The quad's first traced pixel turns every frame from one picked by noise; two rays take a diagonal.
  let noise_size: vec2<u32> = textureDimensions(blue_noise);
  let picked: u32 = u32(textureLoad(blue_noise, ((tile + place) / 2u) % noise_size, 0).r * 4.0);
  let turn: u32 = quad_turn(reflection.frame, picked);
  let first: u32 = select(turn, turn & 2u, budget == 2u);
  var is_traced: array<bool, 4> = array<bool, 4>(false, false, false, false);
  var taken: u32 = 0u;

  for (var step: u32 = 0u; step < 4u; step++) {
    let corner: u32 = QUAD_ORDER[(first + step) % 4u];

    if (needs[corner] > 0u && taken < budget) {
      is_traced[corner] = true;
      taken++;
    }
  }

  var mates: array<u32, 4> = array<u32, 4>(0u, 0u, 0u, 0u);

  for (var corner: u32 = 0u; corner < 4u; corner++) {
    if (needs[corner] == 0u || is_traced[corner]) {
      continue;
    }

    var most: f32 = -1.0;
    var nearest: u32 = 0u;

    for (var other: u32 = 0u; other < 4u; other++) {
      let likeness: f32 = surface_likeness(starts[corner], starts[other]);

      if (is_traced[other] && likeness > most) {
        most = likeness;
        nearest = other;
      }
    }

    mates[nearest] |= 1u << corner;
  }

  for (var corner: u32 = 0u; corner < 4u; corner++) {
    if (is_traced[corner]) {
      let at: vec2<u32> = place + vec2<u32>(corner & 1u, corner >> 1u);

      budget_rays[atomicAdd(&budget_count, 1u)] =
        at.x | (at.y << 4u) | (mates[corner] << 8u) | select(0u, BUDGET_DIM_BIT, is_dim);
    }
  }

  workgroupBarrier();

  let count: u32 = atomicLoad(&budget_count);

  // List a tile with any traced pixel for the denoiser, whose stages draw over listed tiles alone.
  if (local == 0u && count > 0u) {
    let slot: u32 = atomicAdd(&denoiser_tile_args[DENOISER_TILE_INSTANCES], 1u);

    if (slot < arrayLength(&denoiser_tiles_out)) {
      denoiser_tiles_out[slot] = screen_tile_entry(group.xy);
    }
  }

  for (var index: u32 = local; index < count; index += 64u) {
    let packed: u32 = budget_rays[index];
    let pixel: vec2<u32> = tile + vec2<u32>(packed & 15u, (packed >> 4u) & 15u);
    let quad: vec2<u32> = pixel & vec2<u32>(~1u);

    scene_mates = (packed >> 8u) & 15u;
    quad_scale = select(1u, DIM_TURNS, (packed & BUDGET_DIM_BIT) != 0u);

    let written: TraceTargets = trace_pixel(vec2<f32>(pixel));

    store_trace(pixel, written);

    for (var corner: u32 = 0u; corner < 4u; corner++) {
      if ((scene_mates & (1u << corner)) != 0u) {
        store_trace(quad + vec2<u32>(corner & 1u, corner >> 1u),
          TraceTargets(written.traced, reflection_end_value(END_SHARED)));
      }
    }
  }
}

// A traced pixel's surface: its world normal, roughness, distance along the view and world position.
struct TracedSurface {
  normal: vec3<f32>,
  roughness: f32,
  distance: f32,
  world: vec3<f32>,
};

// Returns the surface at the frame's texel of a traced pixel, with its roughness, for the guide.
fn traced_surface_at(texel: vec2<i32>) -> TracedSurface {
  var surface: TracedSurface = traced_geometry(texel);

  surface.roughness = material_at(texel).roughness;

  return surface;
}

// Returns the share a puddle covers of the texel that the guide took for a traced pixel.
fn guided_puddle(pixel: vec2<f32>) -> f32 {
  let last: vec2<i32> = vec2<i32>(textureDimensions(guide)) - 1;
  let at: vec2<i32> = clamp(vec2<i32>(pixel), vec2<i32>(0), last);

  return load_frame_target(wet_surface, vec2<i32>(guide_texel(at, textureLoad(guide, at, 0).w))).g;
}

// Returns the material at a frame's texel through the shared `surface_material`.
fn material_at(texel: vec2<i32>) -> SurfaceMaterial {
  let stored: vec4<f32> = textureLoad(albedo_target, texel, 0);
  let wet: vec4<f32> = load_frame_target(wet_surface, texel);

  return gbuffer_surface_material(normal_target, depth_target, texel, vec4<f32>(authored_colour(stored.rgb), stored.a),
    textureLoad(material_target, texel, 0), wet, load_frame_target(wet_reach, texel), lighting.reflection_cut.w,
    is_brdf_shared(lighting));
}

// Returns the normal, distance and position at a frame's texel, with a roughness of zero, for callers that do not need
// the material's reads.
fn traced_geometry(texel: vec2<i32>) -> TracedSurface {
  let depth: f32 = max(textureLoad(depth_target, texel, 0), 1e-7);
  let normal: vec3<f32> = world_direction(octahedral_decode(textureLoad(normal_target, texel, 0).xy));
  let is_level: bool = has_gbuffer_flag(textureLoad(material_target, texel, 0).a, GBUFFER_FLAG_TERRAIN) &&
    (normal.y > LEVEL_UP || load_frame_target(wet_surface, texel).g > PUDDLE_LEAST);
  let uv: vec2<f32> = (vec2<f32>(texel) + 0.5) / camera.viewport.xy;
  let world: vec3<f32> = camera_unproject(vec2<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0), depth);

  return TracedSurface(select(normal, vec3<f32>(0.0, 1.0, 0.0), is_level), 0.0,
    -camera_view_position(vec2<f32>(texel) + 0.5, depth).z, world);
}

// Returns the first frame texel of a traced pixel's block, the origin of the guide's texel.
fn guide_block(pixel: vec2<i32>) -> vec2<i32> {
  return min(vec2<i32>(vec2<f32>(pixel) * reflection.ratio), vec2<i32>(camera.viewport.xy) - 1);
}

// Unpacks the frame texel a traced pixel stands for from the guide's `w`, its place in the block.
fn guide_texel(pixel: vec2<i32>, packed: f32) -> vec2<f32> {
  let place: u32 = u32(packed);

  return vec2<f32>(guide_block(pixel) + vec2<i32>(i32(place & 15u), i32(place >> 4u)));
}

// Unpacks a world normal from the guide's `x`, twelve bits per octahedral axis.
fn guide_normal(packed: f32) -> vec3<f32> {
  let bits: u32 = u32(packed);

  return octahedral_decode(vec2<f32>(vec2<u32>(bits >> 12u, bits & 4095u)) / 4095.0 * 2.0 - 1.0);
}

// Emits a listed tile's quad at the traced size, for the guide, reproject, prefilter and resolve stages.
@vertex
fn vs_traced_tiles(@builtin(vertex_index) vertex: u32, @builtin(instance_index) instance: u32) -> FullscreenVarying {
  let size: vec2<u32> = textureDimensions(traced);

  return denoiser_tile_vertex(vertex, traced_tile_rect(denoiser_tiles[instance], size), vec2<f32>(size));
}

// Emits a listed tile's quad at the eighth-size average's size.
@vertex
fn vs_average_tiles(@builtin(vertex_index) vertex: u32, @builtin(instance_index) instance: u32) -> FullscreenVarying {
  let size: vec2<u32> = textureDimensions(traced);

  return denoiser_tile_vertex(vertex, average_tile_rect(denoiser_tiles[instance], size),
    vec2<f32>(denoiser_average_size(size)));
}

// Emits a listed tile's quad at the frame's size, covering every pixel whose upscale reads one of its traced pixels.
@vertex
fn vs_frame_tiles(@builtin(vertex_index) vertex: u32, @builtin(instance_index) instance: u32) -> FullscreenVarying {
  let size: vec2<u32> = textureDimensions(depth_target);

  return denoiser_tile_vertex(vertex, frame_tile_rect(denoiser_tiles[instance], size, reflection.ratio),
    vec2<f32>(size));
}

// Writes the guide from which the later stages read a traced pixel's surface, so none of them searches its block or
// reads the G-buffer again: the world normal, level for terrain, in `x`, the roughness, the depth, and in `w` the frame
// texel it stands for as its place in the block. Packed values are whole numbers that a float holds exactly, since a
// target's write may turn bit patterns into NaN or flush them as denormals.
@fragment
fn fs_guide(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let pixel: vec2<i32> = vec2<i32>(floor(in.clip.xy));
  let texel: vec2<i32> = traced_texel(vec2<f32>(pixel));
  let surface: TracedSurface = traced_surface_at(texel);
  let place: vec2<u32> = vec2<u32>(texel - guide_block(pixel));
  let normal: vec2<u32> = vec2<u32>(round((octahedral_encode(surface.normal) * 0.5 + 0.5) * 4095.0));

  return vec4<f32>(f32(normal.x * 4096u + normal.y), surface.roughness, textureLoad(depth_target, texel, 0),
    f32(place.x + place.y * 16u));
}

// Returns a traced pixel's surface from this frame's guide.
fn guided_surface(pixel: vec2<f32>) -> TracedSurface {
  let last: vec2<i32> = vec2<i32>(textureDimensions(guide)) - 1;
  let at: vec2<i32> = clamp(vec2<i32>(pixel), vec2<i32>(0), last);
  let read: vec4<f32> = textureLoad(guide, at, 0);
  let texel: vec2<f32> = guide_texel(at, read.w) + 0.5;
  let depth: f32 = max(read.z, 1e-7);
  let uv: vec2<f32> = texel / camera.viewport.xy;
  let world: vec3<f32> = camera_unproject(vec2<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0), depth);

  return TracedSurface(guide_normal(read.x), read.y,
    -camera_view_position(texel, depth).z, world);
}

// Returns a world point's texture coordinates on the last frame's screen, off it for a point behind the camera.
fn previous_uv(world: vec3<f32>) -> vec2<f32> {
  let clip: vec4<f32> = camera.motion_previous * vec4<f32>(world, 1.0);

  return select(vec2<f32>(-1.0), (clip.xy / clip.w) * vec2<f32>(0.5, -0.5) + 0.5, clip.w > 0.0);
}

// Returns the trust in a history sample, from 0 to 1, by how its normal and distance match this frame's.
fn disocclusion(normal: vec3<f32>, held_normal: vec3<f32>, distance: f32, held_distance: f32, weight: f32) -> f32 {
  return exp(-abs(1.0 - max(0.0, dot(normal, held_normal))) * DISOCCLUSION_NORMAL_WEIGHT) *
    exp(-abs(held_distance - distance) / max(distance, 1e-3) * weight);
}

// Returns the last frame's distance, frame count, virtual distance and puddle share at the nearest texel.
fn held_at(uv: vec2<f32>) -> vec4<f32> {
  let size: vec2<f32> = vec2<f32>(textureDimensions(history_held));

  return textureLoad(history_held, vec2<i32>(clamp(floor(uv * size), vec2<f32>(0.0), size - 1.0)), 0);
}

fn history_surface_at(uv: vec2<f32>) -> vec4<f32> {
  return textureSampleLevel(history_surface, history_sampler, uv, 0.0);
}

// Returns the last frame's radiance and its variance, rescaled to this frame's pre-exposure.
fn history_radiance_at(uv: vec2<f32>) -> vec4<f32> {
  let held: vec4<f32> = textureSampleLevel(history_radiance, history_sampler, uv, 0.0);
  let scale: f32 = history_scale(lighting);

  return vec4<f32>(held.rgb * scale, held.a * scale * scale);
}

// Returns the neighbourhood's Gaussian weight `offset` pixels away.
fn neighbourhood_weight(offset: f32) -> f32 {
  let radius: f32 = f32(NEIGHBOURHOOD_RADIUS) + 1.0;

  return exp(-GAUSSIAN_K * offset * offset / (radius * radius));
}

// Mean and variance of a target's colour around a pixel, without untraced pixels.
struct Moments {
  mean: vec3<f32>,
  variance: vec3<f32>,
};

fn neighbourhood(source: texture_2d<f32>, pixel: vec2<f32>) -> Moments {
  let last: vec2<i32> = vec2<i32>(textureDimensions(source)) - 1;
  var mean: vec3<f32> = vec3<f32>(0.0);
  var squares: vec3<f32> = vec3<f32>(0.0);
  var weights: f32 = 0.0;

  for (var y: i32 = -NEIGHBOURHOOD_RADIUS; y <= NEIGHBOURHOOD_RADIUS; y++) {
    for (var x: i32 = -NEIGHBOURHOOD_RADIUS; x <= NEIGHBOURHOOD_RADIUS; x++) {
      let taken: vec4<f32> = textureLoad(source, clamp(vec2<i32>(pixel) + vec2<i32>(x, y), vec2<i32>(0), last), 0);
      let weight: f32 = select(0.0, neighbourhood_weight(f32(x)) * neighbourhood_weight(f32(y)), taken.a >= 0.0);

      mean += taken.rgb * weight;
      squares += taken.rgb * taken.rgb * weight;
      weights += weight;
    }
  }

  let safe: f32 = max(weights, 1e-4);

  return Moments(mean / safe, abs(squares / safe - (mean / safe) * (mean / safe)));
}

// Returns the squared relative difference between the luminance of the history and of this frame.
fn temporal_variance(held: vec3<f32>, fresh: vec3<f32>) -> f32 {
  let before: f32 = traced_luminance(held);
  let now: f32 = traced_luminance(fresh);
  let difference: f32 = abs(before - now) / max(max(before, now), 0.5);

  return difference * difference;
}

// The reprojected history with its frame count in alpha, and its variance.
struct ReprojectedTargets {
  @location(0) reprojected: vec4<f32>,
  @location(1) variance: f32,
};

// Reprojects the last frame's reflection. It is read where the reflected point stood, along the view's ray past the
// surface by the hit's length, if the normals there match as a mirror's would, else where the surface stood if that is
// close to the neighbourhood. A poor match searches the texels around, and is dropped if none is better; a mirror keeps
// no history. Rougher surfaces hold more frames.
@fragment
fn fs_reproject(in: FullscreenVarying) -> ReprojectedTargets {
  let pixel: vec2<f32> = floor(in.clip.xy);
  let fresh: vec4<f32> = textureLoad(traced, vec2<i32>(pixel), 0);
  if (fresh.a < 0.0) {
    return ReprojectedTargets(vec4<f32>(0.0), 0.0);
  }

  let surface: TracedSurface = guided_surface(pixel);
  // Without history a rough reflection is taken as fully noisy, a mirror's as hardly.
  let dropped: ReprojectedTargets = ReprojectedTargets(vec4<f32>(0.0, 0.0, 0.0, 1.0),
    mix(0.1, 1.0, smoothstep(BLURRED_ROUGHNESS.x, BLURRED_ROUGHNESS.y, surface.roughness)));

  // A mirror's ray is the same every frame, so its history would only lag.
  if (reflection.has_history < 0.5 || surface.roughness < MIRROR_ROUGHNESS) {
    return dropped;
  }

  let toward: vec3<f32> = surface.world - camera.position.xyz;
  let through: vec3<f32> = camera.position.xyz + normalize(toward) * (length(toward) + fresh.a);
  let surface_uv: vec2<f32> = previous_uv(surface.world);
  let hit_uv: vec2<f32> = previous_uv(through);
  let surface_held: vec4<f32> = history_surface_at(surface_uv);
  let hit_held: vec4<f32> = history_surface_at(hit_uv);
  let hit_similarity: f32 = dot(normalize(hit_held.xyz + 1e-6), surface.normal);
  let surface_similarity: f32 = dot(normalize(surface_held.xyz + 1e-6), surface.normal);
  var uv: vec2<f32> = surface_uv;
  var held_normal: vec3<f32> = surface_held.xyz;
  var reprojection: vec3<f32> = history_radiance_at(surface_uv).rgb;
  // Match the surface's history by its distance, and the reflected point's by the virtual distance to it.
  var distance: f32 = surface.distance;
  var channel: u32 = 0u;
  var weight: f32 = DISOCCLUSION_DEPTH_WEIGHT;

  if (hit_similarity > REPROJECTION_NORMAL_SIMILARITY && hit_similarity + 1e-3 > surface_similarity &&
    abs(hit_held.w - surface.roughness) < abs(surface_held.w - surface.roughness) + 1e-3) {
    uv = hit_uv;
    held_normal = hit_held.xyz;
    reprojection = history_radiance_at(hit_uv).rgb;
    distance = surface.distance + fresh.a;
    channel = 2u;
    weight = DISOCCLUSION_HIT_WEIGHT;
  } else {
    // Only the surface's history needs the neighbourhood's twenty-five reads.
    let local: Moments = neighbourhood(traced, pixel);
    let away: vec3<f32> = reprojection - local.mean;

    if (dot(away, away) >= SURFACE_DISCARD_VARIANCE * length(local.variance)) {
      return dropped;
    }
  }

  if (any(uv <= vec2<f32>(0.0)) || any(uv >= vec2<f32>(1.0))) {
    return dropped;
  }

  var trust: f32 = disocclusion(surface.normal, held_normal, distance, held_at(uv)[channel], weight);

  // On a poor match, take the best of the history texels around.
  if (trust < DISOCCLUSION_THRESHOLD) {
    let cell: vec2<f32> = 1.0 / vec2<f32>(textureDimensions(history_held));
    let centre: vec2<f32> = uv;

    for (var y: i32 = -1; y <= 1; y++) {
      for (var x: i32 = -1; x <= 1; x++) {
        let near: vec2<f32> = centre + vec2<f32>(f32(x), f32(y)) * cell;
        let match_near: f32 = disocclusion(surface.normal, history_surface_at(near).xyz, distance,
          held_at(near)[channel], weight);

        if (match_near > trust) {
          trust = match_near;
          uv = near;
        }
      }
    }

    reprojection = history_radiance_at(uv).rgb;
  }

  if (trust < DISOCCLUSION_THRESHOLD) {
    return dropped;
  }

  // A rough reflection is noisy and held long, a near-mirror's for a few frames.
  let most: f32 = mix(MIRROR_FRAMES, max(8.0, MOST_SAMPLES * (1.0 - exp(-surface.roughness * 100.0))),
    smoothstep(BLURRED_ROUGHNESS.x, BLURRED_ROUGHNESS.y, surface.roughness));
  let samples: f32 = min(most, held_at(uv).y * trust + 1.0);
  let variance: f32 = mix(temporal_variance(fresh.rgb, reprojection), max(history_radiance_at(uv).a, 0.0), 1.0 /
    samples);

  return ReprojectedTargets(vec4<f32>(reprojection, samples), variance);
}

// Averages the traced reflection over each 8x8 block, with bright pixels weighted down and 0.3 of the reprojected
// history mixed in where there is any.
@fragment
fn fs_average(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let base: vec2<i32> = vec2<i32>(floor(in.clip.xy)) * 8;
  let last: vec2<i32> = vec2<i32>(textureDimensions(traced)) - 1;
  var sum: vec3<f32> = vec3<f32>(0.0);
  var weights: f32 = 0.0;

  for (var y: i32 = 0; y < 8; y++) {
    for (var x: i32 = 0; x < 8; x++) {
      let at: vec2<i32> = base + vec2<i32>(x, y);

      if (any(at > last)) {
        continue;
      }

      let fresh: vec4<f32> = textureLoad(traced, at, 0);
      let held: vec4<f32> = textureLoad(reprojected, at, 0);
      let radiance: vec3<f32> = select(fresh.rgb, mix(fresh.rgb, held.rgb, 0.3), held.a > 1.0);
      let weight: f32 = max(exp(-traced_luminance(radiance) * AVERAGE_LUMINANCE_WEIGHT), 1e-2);

      if (fresh.a >= 0.0 && all(radiance == radiance) && weight <= 1e3) {
        sum += radiance * weight;
        weights += weight;
      }
    }
  }

  return vec4<f32>(sum / max(weights, 1e-3), 1.0);
}

// Returns the eighth-size average at a traced pixel, bilinear.
fn average_at(pixel: vec2<f32>) -> vec3<f32> {
  let size: vec2<f32> = vec2<f32>(textureDimensions(average)) * 8.0;

  return textureSampleLevel(average, history_sampler, (pixel + 0.5) / size, 0.0).rgb;
}

// Returns the weight of a neighbour's radiance by its difference from the average, falling faster with the variance.
fn radiance_weight(around: vec3<f32>, neighbour: vec3<f32>, variance: f32) -> f32 {
  return max(exp(-(RADIANCE_WEIGHT_BIAS + variance * RADIANCE_WEIGHT_VARIANCE) * length(around - neighbour)), 1e-2);
}

// Filters the trace over fifteen taps around each pixel, weighted by how close their normal and plane are to the
// pixel's and their radiance to the average, and more the noisier the pixel. Mirrors and pixels without variance pass
// through. Alpha holds the variance.
@fragment
fn fs_prefilter(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let pixel: vec2<f32> = floor(in.clip.xy);
  let centre: vec4<f32> = textureLoad(traced, vec2<i32>(pixel), 0);

  if (centre.a < 0.0) {
    return UNTRACED;
  }

  let spread: f32 = textureLoad(variance, vec2<i32>(pixel), 0).x;
  let surface: TracedSurface = guided_surface(pixel);

  if (spread <= 0.0 || surface.roughness < 1e-4 || surface.roughness > lighting.reflection_cut.y) {
    return vec4<f32>(centre.rgb, max(spread, 0.0));
  }

  let around: vec3<f32> = average_at(pixel);
  let last: vec2<i32> = vec2<i32>(textureDimensions(traced)) - 1;
  // A near-mirror is not blurred with its neighbours.
  let noisy: f32 = max(PREFILTER_VARIANCE_BIAS, 1.0 - exp(-spread * PREFILTER_VARIANCE_WEIGHT)) *
    smoothstep(BLURRED_ROUGHNESS.x, BLURRED_ROUGHNESS.y, surface.roughness);
  var weights: f32 = radiance_weight(around, centre.rgb, spread);
  var sum: vec3<f32> = centre.rgb * weights;
  var variances: f32 = spread * weights * weights;

  // At the frame's own size the pixels are four times as dense as at half size, and the first eight taps are enough.
  let taps: u32 = select(15u, 8u, reflection.ratio <= 1.0);

  for (var tap: u32 = 0u; tap < taps; tap++) {
    let at: vec2<i32> = clamp(vec2<i32>(pixel) + PREFILTER_TAPS[tap], vec2<i32>(0), last);
    let neighbour: vec4<f32> = textureLoad(traced, at, 0);

    if (neighbour.a < 0.0) {
      continue;
    }

    let other: TracedSurface = guided_surface(vec2<f32>(at));
    let off_plane: f32 = abs(dot(surface.normal, other.world - surface.world));
    let weight: f32 = pow(max(dot(surface.normal, other.normal), 0.0), PREFILTER_NORMAL_SIGMA) *
      exp(-off_plane / max(surface.distance * PREFILTER_PLANE, 1e-3)) *
      radiance_weight(around, neighbour.rgb, spread) * noisy;

    weights += weight;
    sum += neighbour.rgb * weight;
    variances += weight * weight * textureLoad(variance, at, 0).x;
  }

  return vec4<f32>(sum / weights, variances / (weights * weights));
}

// This frame's history: the reflection and its variance; the world normal and roughness; the distance along the view,
// the frame count, the virtual distance to the reflected point, and the share a puddle covers.
struct ResolvedTargets {
  @location(0) radiance: vec4<f32>,
  @location(1) surface: vec4<f32>,
  @location(2) held: vec4<f32>,
};

// Blends the prefiltered reflection with the reprojected history by its frame count. The history is first clipped to
// the neighbourhood's spread around its mean (Playdead's box clip), and the new reflection is pulled towards the
// average while the history is short.
@fragment
fn fs_resolve(in: FullscreenVarying) -> ResolvedTargets {
  let pixel: vec2<f32> = floor(in.clip.xy);
  let centre: vec4<f32> = textureLoad(prefiltered, vec2<i32>(pixel), 0);

  if (centre.a < 0.0) {
    return ResolvedTargets(UNTRACED, vec4<f32>(0.0), vec4<f32>(0.0));
  }

  let surface: TracedSurface = guided_surface(pixel);
  let held: vec4<f32> = textureLoad(reprojected, vec2<i32>(pixel), 0);
  let length_met: f32 = max(textureLoad(traced, vec2<i32>(pixel), 0).a, 0.0);
  let kept: ResolvedTargets = ResolvedTargets(vec4<f32>(0.0), vec4<f32>(surface.normal, surface.roughness),
    vec4<f32>(surface.distance, held.a, surface.distance + length_met,
      guided_puddle(pixel)));

  if (centre.r + centre.g + centre.b < RADIANCE_THRESHOLD) {
    return kept;
  }

  let samples: f32 = max(held.a, 1.0);
  let around: vec3<f32> = average_at(pixel);
  let local: Moments = neighbourhood(prefiltered, pixel);
  let spread: vec3<f32> = (sqrt(local.variance) + length(local.mean - around)) * HISTORY_CLIP * 1.4;
  let mean: vec3<f32> = mix(local.mean, around, 0.2);
  let clipped: vec3<f32> = clip_box(mean - spread, mean + spread, held.rgb);
  let weight: f32 = 1.0 - 1.0 / samples;
  let blurred: f32 = smoothstep(BLURRED_ROUGHNESS.x, BLURRED_ROUGHNESS.y, surface.roughness);
  var fresh: vec3<f32> = mix(centre.rgb, around, blurred / (samples + 1.0));

  fresh = mix(fresh, clip_box(around - spread, around + spread, fresh), blurred);

  var resolved: vec3<f32> = mix(fresh, clipped, weight);
  var variance: f32 = mix(temporal_variance(resolved, clipped), centre.a, weight);

  if (any(resolved != resolved) || variance != variance) {
    resolved = vec3<f32>(0.0);
    variance = 0.0;
  }

  return ResolvedTargets(vec4<f32>(resolved, variance), kept.surface, kept.held);
}

// Weights of a traced pixel for a frame's pixel: the power of the cosine between their normals, and the falloff per
// unit of difference in roughness.
const UPSAMPLE_NORMAL_POWER: f32 = 8.0;
const UPSAMPLE_ROUGHNESS_SCALE: f32 = 20.0;

// Upsamples the resolved reflection to a frame pixel from the four traced pixels around it, weighted by their bilinear
// share and by how close their distance, world normal and roughness, all from the guide, are to the pixel's. Returns
// `UNTRACED` where none fits.
fn guided_upsample(pixel: vec2<f32>, normal: vec3<f32>, distance: f32, roughness: f32) -> vec4<f32> {
  let ratio: f32 = reflection.ratio;
  let last: vec2<f32> = vec2<f32>(textureDimensions(resolved)) - 1.0;
  let base: vec2<f32> = floor(pixel / ratio);
  let fraction: vec2<f32> = (pixel - base * ratio) / ratio;
  var sum: vec4<f32> = vec4<f32>(0.0);
  var weights: f32 = 0.0;

  for (var corner: u32 = 0u; corner < 4u; corner++) {
    let offset: vec2<f32> = vec2<f32>(f32(corner & 1u), f32(corner >> 1u));
    let at: vec2<i32> = vec2<i32>(clamp(base + offset, vec2<f32>(0.0), last));
    let texel: vec4<f32> = textureLoad(resolved, at, 0);
    let read: vec4<f32> = textureLoad(guide, at, 0);
    let shown: vec2<f32> = guide_texel(at, read.w) + 0.5;
    let there: f32 = -camera_view_position(shown, max(read.z, 1e-7)).z;
    let facing: f32 = pow(saturate(dot(guide_normal(read.x), normal)),
      UPSAMPLE_NORMAL_POWER);
    let alike: f32 = 1.0 / (1.0 + UPSAMPLE_ROUGHNESS_SCALE * abs(read.y - roughness));
    let bilinear: f32 = mix(1.0 - fraction.x, fraction.x, offset.x) * mix(1.0 - fraction.y, fraction.y, offset.y);
    let difference: f32 = abs(there - distance) / max(distance, 1e-3);
    let weight: f32 = select(0.0, bilinear * facing * alike / (difference * difference + 1e-3),
      texel.a >= 0.0 && read.z > 0.0);

    sum += texel * weight;
    weights += weight;
  }

  if (weights <= 1e-6) {
    return UNTRACED;
  }

  return sum / weights;
}

// Returns whether any of the four traced pixels around a frame pixel holds a reflection, which spares a dry frame every
// other read.
fn is_any_traced(pixel: vec2<f32>) -> bool {
  let last: vec2<f32> = vec2<f32>(textureDimensions(resolved)) - 1.0;
  let base: vec2<f32> = floor(pixel / reflection.ratio);

  for (var corner: u32 = 0u; corner < 4u; corner++) {
    let offset: vec2<f32> = vec2<f32>(f32(corner & 1u), f32(corner >> 1u));

    if (textureLoad(resolved, vec2<i32>(clamp(base + offset, vec2<f32>(0.0), last)), 0).a >= 0.0) {
      return true;
    }
  }

  return false;
}

// Share of this frame's reflection in the full-size history, which keeps about the four frames that give each cell of a
// block its own ray, and the difference in distance, as a share of it, at which the history is dropped.
const UPSCALE_FRESH: f32 = 0.25;
const UPSCALE_MOVED: f32 = 0.1;

// Upscales the reflection to the frame's size with a history of its own, which rebuilds the detail that the smaller
// trace cannot hold in one frame, with or without antialiasing. The resolve is upsampled by depth, normal and
// roughness, then blended into the last frame's result (`accumulated_reflection`). Alpha holds the distance along the
// view, which the next frame checks, or is negative where untraced.
@fragment
fn fs_upscale(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let pixel: vec2<f32> = floor(in.clip.xy);
  let texel: vec2<i32> = vec2<i32>(pixel);
  let depth: f32 = textureLoad(depth_target, texel, 0);

  if (depth <= 0.0) {
    return UNTRACED;
  }

  var surface: TracedSurface;
  var current: vec4<f32>;

  // At the frame's own size the resolve and the guide are read directly.
  if (reflection.ratio <= 1.0) {
    current = textureLoad(resolved, min(texel, vec2<i32>(textureDimensions(resolved)) - 1), 0);

    if (current.a < 0.0) {
      return UNTRACED;
    }

    surface = guided_surface(pixel);
  } else {
    if (!is_any_traced(pixel)) {
      return UNTRACED;
    }

    surface = traced_surface_at(texel);
    current = guided_upsample(pixel, surface.normal, surface.distance, surface.roughness);

    if (current.a < 0.0) {
      return UNTRACED;
    }
  }

  return vec4<f32>(accumulated_reflection(current.rgb, pixel, surface), surface.distance);
}

// Returns where the last frame showed the reflection of a surface that reflects something `reach` away. A flat mirror's
// picture stands where the reflected point does, a bent or rough surface's moves with the surface, and between them it
// lies on the way from one to the other. `puddle` is the share a puddle covers, flat whatever its ripples.
fn previous_reflection_uv(surface: TracedSurface, reach: f32, puddle: f32) -> vec2<f32> {
  let own: vec2<f32> = previous_uv(surface.world);
  let sharp: f32 = 1.0 - smoothstep(BLURRED_ROUGHNESS.x, BLURRED_ROUGHNESS.y, surface.roughness);

  if (sharp <= 0.0) {
    return own;
  }

  let toward: vec3<f32> = normalize(surface.world - camera.position.xyz);
  let mirrored: vec2<f32> = previous_uv(surface.world + toward * reach);

  if (any(mirrored <= vec2<f32>(0.0)) || any(mirrored >= vec2<f32>(1.0))) {
    return own;
  }

  let is_flat: bool = puddle > PUDDLE_LEAST ||
    dot(normalize(history_surface_at(mirrored).xyz + 1e-6), surface.normal) > REPROJECTION_NORMAL_SIMILARITY;

  return select(own, mix(own, mirrored, sharp), is_flat);
}

// Blends a pixel's full-size reflection into the last frame's, read where that frame showed it
// (`previous_reflection_uv`) and clipped to the resolve's neighbourhood around the pixel's block. The history is
// dropped where another surface stood there, by its distance and its puddle.
fn accumulated_reflection(current: vec3<f32>, pixel: vec2<f32>, surface: TracedSurface) -> vec3<f32> {
  let before: f32 = (camera.motion_previous * vec4<f32>(surface.world, 1.0)).w;

  if (reflection.has_history < 0.5 || before <= 0.0) {
    return current;
  }

  let last: vec2<i32> = vec2<i32>(textureDimensions(resolved)) - 1;
  let block: vec2<i32> = min(vec2<i32>(pixel / reflection.ratio), last);
  let puddle: f32 = load_frame_target(wet_surface, vec2<i32>(pixel)).g;
  let uv: vec2<f32> = previous_reflection_uv(surface, max(textureLoad(traced, block, 0).a, 0.0), puddle);

  if (any(uv < vec2<f32>(0.0)) || any(uv > vec2<f32>(1.0))) {
    return current;
  }

  let stored: vec4<f32> = textureSampleLevel(history_full, history_sampler, uv, 0.0);
  let held: vec4<f32> = vec4<f32>(stored.rgb * history_scale(lighting), stored.a);

  if (held.a < 0.0 || abs(held.a - before) > before * UPSCALE_MOVED || !is_same_puddle(held_at(uv), puddle)) {
    return current;
  }

  var least: vec3<f32> = current;
  var most: vec3<f32> = current;

  for (var y: i32 = -1; y <= 1; y++) {
    for (var x: i32 = -1; x <= 1; x++) {
      let around: vec4<f32> = textureLoad(resolved, clamp(block + vec2<i32>(x, y), vec2<i32>(0), last), 0);

      if (around.a >= 0.0) {
        least = min(least, around.rgb);
        most = max(most, around.rgb);
      }
    }
  }

  let kept: vec3<f32> = clip_box(least, most, held.rgb);
  let blended: vec3<f32> = mix(kept, current, UPSCALE_FRESH);

  return select(current, blended, all(blended == blended));
}

// Clips a colour outside a box towards the box's centre, onto its surface.
fn clip_box(least: vec3<f32>, most: vec3<f32>, colour: vec3<f32>) -> vec3<f32> {
  let centre: vec3<f32> = 0.5 * (most + least);
  let extent: vec3<f32> = 0.5 * (most - least) + 0.001;
  let away: vec3<f32> = colour - centre;
  let units: vec3<f32> = abs(away / extent);
  let furthest: f32 = max(max(units.x, units.y), units.z);

  return select(colour, centre + away / furthest, furthest > 1.0);
}

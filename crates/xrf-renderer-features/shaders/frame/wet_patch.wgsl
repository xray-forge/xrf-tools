#import "common/camera"
#import "common/octahedral"
#import "common/rain_shadow_map"
#import "common/rain_rings"
#import "common/fullscreen"
#import "common/wet"
#import "common/wet_darkening"
#import "common/puddle_shore"
#import "common/puddle_site"
#import "common/relief"

// `rain_patch_normal` (`r3_rendertarget_draw_rain.cpp`): where the rain reaches a surface near the camera, bends its
// normal in view space by splashes on what faces up and by water running down what stands, and writes its wetness
// weighted by the albedo's brightness. Computed in the engine's axes, so the ripples run as in the game.

// The G-buffer with its material flags, the rain shadow map, `s_water` (slices of a volume of rippling normals),
// `s_waterFall` (normals of running water), the puddled wetting's ripples, puddle noise and puddle normals, and the
// settings.
#import "generated/frame/wet_patch"

// Returns the value of the vanilla or of the extended engine.
fn engine_value(vanilla: f32, extended: f32) -> f32 {
  return select(vanilla, extended, wet.is_extended > 0.5);
}

// Rates per second of the rain's clock, each repeating a whole number of times in `RainUniform::CLOCK_PERIOD`: the runs
// through the splashes' volume (vanilla, extended); the flow's slide down a wall, in steps of a tenth by how upright it
// is, and its pace (vanilla, extended); and the rain rings, times each layer's speed (`RIPPLE_LAYER_SPEEDS`).
const SPLASH_PACE: vec2<f32> = vec2<f32>(3.0, 1.0);
const FLOW_SLIDE_STEPS: f32 = 10.0;
const FLOW_SLIDE_PACE: vec2<f32> = vec2<f32>(0.5, 0.3);
const RIPPLE_PACE: f32 = 0.85;

// Returns the view depth in metres past which the engine's splashes and flow wet nothing.
fn engine_reach() -> f32 {
  return engine_value(20.0, 25.0);
}

// Returns the view depth in metres past which nothing wets a surface: the farthest of the engine's reach, the
// reflections' where they trace, and the puddles' where they gather. The last two are measured from the camera, never
// shorter than the view depth, so a point this deep is past them too.
fn wet_limit() -> f32 {
  let traced: f32 = select(0.0, wet.reach.y, wet.reach.x > 0.5);
  let puddled: f32 = select(0.0, wet.puddle_state.x, wet.puddle_state.y > 0.0);

  return max(engine_reach(), max(traced, puddled));
}

// Returns the share of the rain that reaches a point facing `world_normal` (`cover_reached`), with the wetness creeping
// in under a cover by the level's soak. `pixel` turns the creep's taps.
fn rain_reached(world: vec3<f32>, world_normal: vec3<f32>, pixel: vec2<f32>) -> f32 {
  let noise: f32 = gradient_noise(pixel + wet.cover_state.w);

  return cover_reached(cover, cover_pyramid, slanted_rain, wet.cover, wet.cover_state.xy, world, world_normal,
    wet.cover_state.z, noise);
}

// `GetNVNMap`: samples the splashes' volume at a position and time, wrapped and blended between slices, as a normal
// laid flat.
fn splash_normal(place: vec2<f32>, moment: f32) -> vec3<f32> {
  let layers: f32 = f32(textureNumLayers(splash));
  let along: f32 = fract(moment) * layers - 0.5;
  let first: f32 = floor(along);
  let near: i32 = i32((first + layers) % layers);
  let far: i32 = i32((first + 1.0) % layers);
  let water: vec4<f32> = mix(
    textureSampleLevel(splash, wet_sampler, place, near, 0.0),
    textureSampleLevel(splash, wet_sampler, place, far, 0.0),
    along - first,
  ) - 0.5;

  return vec3<f32>(water.w * 6.0, engine_value(0.0, 0.1), water.z * 6.0);
}

// `GetWaterNMap`: samples the flow's normal, laid flat.
fn flow_normal(at: vec2<f32>) -> vec3<f32> {
  let water: vec3<f32> = (textureSampleLevel(flow, wet_sampler, at, 0.0).xzy - 0.5) * 2.0 * engine_value(0.3, 0.4);

  return vec3<f32>(water.x, engine_value(0.0, 0.1), water.z);
}

// The engine's wetting of a surface near the camera (`rain_patch_normal`): the view space bend of its normal by
// splashes and running water, scaled by the falling rain's density, and its wetness, scaled by the level's, which
// settles at that density in steady rain and dries after it.
struct EngineWetting {
  bent: vec3<f32>,
  wetness: f32,
};

// Returns the engine's wetting of a surface that the rain reaches by the share `reached`. Without `is_splashed` only
// running water bends its normal.
fn engine_wetting(
  position: vec3<f32>,
  world: vec3<f32>,
  world_normal: vec3<f32>,
  reached: f32,
  is_splashed: bool,
) -> EngineWetting {
  // The engine's axes, with `z` negated.
  let place: vec3<f32> = vec3<f32>(world.x, world.y, -world.z);
  let facing: vec3<f32> = vec3<f32>(world_normal.x, world_normal.y, -world_normal.z);
  let fade: f32 = 1.0 - smoothstep(5.0, engine_reach(), -position.z);
  // `-dot(Ldynamic_dir, N)` for rain falling straight down.
  let up: f32 = facing.y;
  let near: f32 = reached * fade * fade * saturate(up * 10.0 + 10.0 * 0.5 + 0.5);
  let wetness: f32 = near * wet.puddles.x;
  let upward: f32 = max(up, 0.0);
  // Nothing within 0.8 m, where the engine has the weapon in hand.
  let applied: f32 = near * wet.density * smoothstep(0.8, 0.9, length(position));
  var water: vec3<f32> = vec3<f32>(0.0);

  // Read the splash and flow maps only where they bend the normal, not while the level dries or past the engine's
  // reach.
  if (applied > 0.0) {
    let along: vec3<f32> = place / 2.0;
    let slide: f32 = ceil((1.0 - upward) * FLOW_SLIDE_STEPS) / FLOW_SLIDE_STEPS *
      engine_value(FLOW_SLIDE_PACE.x, FLOW_SLIDE_PACE.y);
    let fall_x: vec3<f32> = flow_normal(vec2<f32>(along.z, along.y + wet.time * slide));
    let fall_z: vec3<f32> = flow_normal(vec2<f32>(along.x, along.y + wet.time * slide));

    if (is_splashed) {
      water = splash_normal(place.xz, wet.time * engine_value(SPLASH_PACE.x, SPLASH_PACE.y)) * (upward * applied);
    }

    water += fall_x.yxz * (abs(facing.x) * applied);
    water += fall_z.zxy * (abs(facing.z) * applied);
  }

  return EngineWetting((camera.view * vec4<f32>(water.x, water.y, -water.z, 0.0)).xyz, wetness);
}

// Share of the reflections' reach (`wet.reach.y`, metres) from which the wetness fades out.
const REACH_FADE: f32 = 0.8;
// Most gloss the wetting brings a surface to where the reflections trace, below a puddle's water. The engine's gain of
// up to 0.8 on a bright surface's gloss would make it a mirror that sparkles in every bump.
const WET_GLOSS_MOST: f32 = 0.6;
// Wetness where the reflections trace. A wet spell wets every surface the rain reaches alike, to the spell's peak
// (`wet.drying.x`), fully from `WET_FULL`. When it stops, surfaces dry in turn as the share of the peak left
// (`wet.drying.y`) falls, those that hold least water first (`wet_retention`), with an edge softened over `DRY_SOFT`.
//
// Water held by a spot is the sum of:
// - `RETAIN_BASE`;
// - `RETAIN_FLAT` where it lies flat, over a normal's up of `RETAIN_FLAT_FROM`, so walls and slopes dry first;
// - `RETAIN_SINK` at the deepest of the marched relief, so cracks dry last;
// - `RETAIN_HOLLOW` in a hollow of the level surface, `HOLLOW_DEPTH` metres under the ground `HOLLOW_SPAN` metres
//   around;
// - up to `RETAIN_DRIFT` either way of smooth noise over `DRIFT_TILES` metres, so stretches dry at different times.
//
// `WET_GLOSS_SHARE` stands for the albedo's brightness in the engine's gloss gain, the same for every texel, so no
// texel crosses the trace's cut alone.
const WET_FULL: f32 = 0.66;
const DRY_SOFT: f32 = 0.2;
const RETAIN_BASE: f32 = 0.1;
const RETAIN_FLAT: f32 = 0.25;
const RETAIN_FLAT_FROM: vec2<f32> = vec2<f32>(0.7, 0.97);
const RETAIN_SINK: f32 = 0.35;
const RETAIN_HOLLOW: f32 = 0.35;
const HOLLOW_DEPTH: f32 = 0.1;
const HOLLOW_SPAN: f32 = 2.0;
const RETAIN_DRIFT: f32 = 0.25;
const DRIFT_TILES: vec2<f32> = vec2<f32>(37.0, 11.0);
const WET_GLOSS_SHARE: f32 = 0.45;

// Metres below the water's surface over which the ground turns from wetted to under water, so a shore shows no step.
const UNDER_WATER_BAND: f32 = 0.05;

// Returns how far a point is under the level's water, from 0 at the surface to 1 a band below, and 0 where there is
// none.
fn under_water(world: vec3<f32>) -> f32 {
  let surface: f32 = top_down_height(surface_water, wet.water, wet.surface_shape.x, wet.surface_shape.y, world);

  return smoothstep(0.0, UNDER_WATER_BAND, surface - world.y);
}

// Returns Hoskins's hash of a lattice point, from 0 to 1. It uses no sine, so it is the same on every GPU.
fn lattice_hash(point: vec2<f32>) -> f32 {
  var mixed: vec3<f32> = fract(vec3<f32>(point.x, point.y, point.x) * 0.1031);

  mixed += dot(mixed, mixed.yzx + 33.33);

  return fract((mixed.x + mixed.y) * mixed.z);
}

// Returns smooth value noise from 0 to 1 over a lattice of unit spacing.
fn value_noise(place: vec2<f32>) -> f32 {
  let cell: vec2<f32> = floor(place);
  let share: vec2<f32> = fract(place);
  let eased: vec2<f32> = share * share * (3.0 - 2.0 * share);
  let top: f32 = mix(lattice_hash(cell), lattice_hash(cell + vec2<f32>(1.0, 0.0)), eased.x);
  let bottom: f32 = mix(lattice_hash(cell + vec2<f32>(0.0, 1.0)), lattice_hash(cell + vec2<f32>(1.0, 1.0)), eased.x);

  return mix(top, bottom, eased.y);
}

// Returns how long a point holds water as the level dries, from 0, first to dry, to 1, last. `sink` is its depth in the
// marched relief.
fn wet_retention(world: vec3<f32>, world_normal: vec3<f32>, sink: f32) -> f32 {
  let flat: f32 = smoothstep(RETAIN_FLAT_FROM.x, RETAIN_FLAT_FROM.y, world_normal.y);
  let drift: f32 = 0.6 * value_noise(world.xz / DRIFT_TILES.x + 0.37) + 0.4 * value_noise(world.zx / DRIFT_TILES.y);
  var retention: f32 = RETAIN_BASE + RETAIN_FLAT * flat + RETAIN_SINK * sink + (drift - 0.5) * 2.0 * RETAIN_DRIFT;

  if (wet.is_puddled > 0.5 && flat > 0.0) {
    let around: f32 = 0.25 * (lowest_at(world.xz + vec2<f32>(HOLLOW_SPAN, 0.0)) +
      lowest_at(world.xz - vec2<f32>(HOLLOW_SPAN, 0.0)) + lowest_at(world.xz + vec2<f32>(0.0, HOLLOW_SPAN)) +
      lowest_at(world.xz - vec2<f32>(0.0, HOLLOW_SPAN)));

    retention += RETAIN_HOLLOW * saturate((around - lowest_at(world.xz)) / HOLLOW_DEPTH) * flat;
  }

  return saturate(retention);
}

// Returns a point's wetness by the wet spell, from 0 to 1: the peak's while it rains, and while drying only until the
// share of the peak left falls below the point's turn.
fn patch_wetness(world: vec3<f32>, world_normal: vec3<f32>, sink: f32) -> f32 {
  let film: f32 = saturate(wet.drying.x / WET_FULL);

  // While it rains on, the whole peak is left, and no point's turn has come.
  if (wet.drying.y >= 1.0) {
    return film;
  }

  let turn: f32 = (1.0 - wet_retention(world, world_normal, sink)) * (1.0 - DRY_SOFT);

  return film * smoothstep(0.0, 1.0, saturate((wet.drying.y - turn) / DRY_SOFT));
}

// Returns a surface's wetness from 0 to 1: the engine's, which fades out from 5 m to its reach, or, where the
// reflections trace (`wet.reach.x`), that of the wet spell (`patch_wetness`) as far as the rain `reached` the point,
// fading out at the reflections' reach. The latter gives the reflections wet gloss over the whole ground, not only a
// ring around the camera.
fn surface_wetness(
  wetting: EngineWetting,
  reached: f32,
  world: vec3<f32>,
  world_normal: vec3<f32>,
  position: vec3<f32>,
  sink: f32,
) -> f32 {
  if (wet.reach.x < 0.5) {
    return wetting.wetness;
  }

  let facing_up: f32 = saturate(world_normal.y * 10.0 + 10.0 * 0.5 + 0.5);

  return reached * patch_wetness(world, world_normal, sink) * facing_up *
    smoothstep(wet.reach.y, wet.reach.y * REACH_FADE, length(position));
}

// Returns the part of a gloss gain that the lights' specular leaves out. Where the reflections trace it is all of it:
// the engine's specular has no roughness to blur a wet sheen, which would glint like silk, and the reflections give the
// wet look. Elsewhere it is only the gain beyond the engine's own wetting (`EngineWetting::wetness`).
fn reach_gloss(gain: f32, engine_wetness: f32, brightness: f32, gloss: f32) -> f32 {
  if (wet.reach.x > 0.5) {
    return gain;
  }

  let engine_gain: f32 = min(engine_wetness * brightness * select(0.8, 1.0, wet.is_extended > 0.5), 1.0 - gloss);

  return max(gain - engine_gain, 0.0);
}

// Output of the engine's patch: the patch for the light target, and the gloss the lights leave out with the whole gain
// and, where the reflections trace, how far the surface is wetted.
struct EngineWetTargets {
  @location(0) patched: vec4<f32>,
  @location(1) reach: vec4<f32>,
};

// Returns the wetness that raises a surface's gloss: an even share of `wetness` where the reflections trace, else the
// engine's, weighted by the albedo's brightness (`soaked`). Foliage and grass (`marks`) always take the engine's, since
// an even gloss would light dark leaves white against the sky.
fn glossing_wetness(wetness: f32, soaked: f32, marks: f32) -> f32 {
  let is_leafy: bool = has_gbuffer_flag(marks, GBUFFER_FLAG_FLORA) || has_gbuffer_flag(marks, GBUFFER_FLAG_PLANT);

  return select(soaked, wetness * WET_GLOSS_SHARE, wet.reach.x > 0.5 && !is_leafy);
}

// Returns the gloss gained by a wetness, 0.8 per unit or 1 on the extended engine, limited so the surface stays within
// `WET_GLOSS_MOST` where the reflections trace.
fn wet_gloss_gain(soaked: f32, gloss: f32) -> f32 {
  let gain: f32 = soaked * select(0.8, 1.0, wet.is_extended > 0.5);

  return select(gain, min(gain, max(WET_GLOSS_MOST - gloss, 0.0)), wet.reach.x > 0.5);
}

@fragment
fn fs_wet_patch(in: FullscreenVarying) -> EngineWetTargets {
  let texel: vec2<i32> = vec2<i32>(in.clip.xy);
  let depth: f32 = textureLoad(depth_target, texel, 0);

  // Depth is reversed: zero where nothing is drawn.
  if (depth <= 0.0) {
    discard;
  }

  let albedo: vec4<f32> = textureLoad(albedo_target, texel, 0);
  let normal: vec3<f32> = normalize(octahedral_decode(textureLoad(normal_target, texel, 0).xy));
  let position: vec3<f32> = camera_view_position(in.clip.xy, depth);
  let size: vec2<f32> = camera.viewport.xy;
  let ndc: vec2<f32> = vec2<f32>(in.clip.x / size.x * 2.0 - 1.0, 1.0 - in.clip.y / size.y * 2.0);
  let world: vec3<f32> = camera_unproject(ndc, depth);

  // Past every wetting's reach, keep the drawn normal, dry.
  if (-position.z >= wet_limit()) {
    return EngineWetTargets(vec4<f32>(octahedral_encode(normalize(normal)), 0.0, 0.0), vec4<f32>(0.0));
  }

  let rotation: mat3x3<f32> = transpose(mat3x3<f32>(camera.view[0].xyz, camera.view[1].xyz, camera.view[2].xyz));
  let world_normal: vec3<f32> = normalize(rotation * normal);
  let reached: f32 = rain_reached(world, world_normal, in.clip.xy);
  let wetting: EngineWetting = engine_wetting(position, world, world_normal, reached, true);
  let wetness: f32 = surface_wetness(wetting, reached, world, world_normal, position,
    textureLoad(relief_target, texel, 0).r);

  let is_traced: bool = wet.reach.x > 0.5;
  // The wetness weighted by the albedo's brightness, and the gloss the surface gains.
  let brightness: f32 = dot(albedo.rgb, vec3<f32>(0.33));
  let soaked: f32 = wetness * brightness;
  let gain: f32 = wet_gloss_gain(glossing_wetness(wetness, soaked, textureLoad(material_target, texel, 0).a), albedo.a);

  return EngineWetTargets(
    vec4<f32>(octahedral_encode(normalize(normal + wetting.bent)), gain,
      darkening_wetness(wetness, soaked, albedo.a, is_traced)),
    vec4<f32>(reach_gloss(gain, wetting.wetness, brightness, albedo.a), 0.0, gain, select(0.0, wetness, is_traced)),
  );
}

// Rain rings of the puddles: the metres over which they fade out, the speeds of their three layers, and the offsets of
// the second and third.
const RIPPLE_REACH: f32 = 15.0;
const RIPPLE_LAYER_SPEEDS: vec3<f32> = vec3<f32>(1.05, 1.31, 1.58);
const RIPPLE_LAYER_OFFSETS: vec4<f32> = vec4<f32>(0.5, 0.25, 0.31, 0.5);
// Period in metres of the puddles' noise and of their ripples' normals, and the strength of the rain's ripples.
const PUDDLE_TILE: f32 = 60.0;
const PUDDLE_RIPPLE_TILE: f32 = 12.0;
const PUDDLE_RIPPLE_SHARE: f32 = 0.5;
// Strength of the refractive drops' own rings on a puddle, with the bend limited to `RIPPLE_BEND_MOST`. Each ring
// stands alone where the maps' layers overlap, so it must be strong enough to read; lighter rain draws fewer rings, not
// weaker ones.
const RINGS_STRENGTH: f32 = 20.0;
// Border of a puddle, as shares of its radius: the noise that moves it every `PUDDLE_EDGE_TILE` metres, the puddles'
// own noise over `PUDDLE_TILE`, and its softness. `PUDDLE_STRETCH` (`common/puddle_site`) limits its elongation.
const PUDDLE_EDGE_TILE: f32 = 8.0;
const PUDDLE_EDGE_SHAPE: f32 = 0.35;
const PUDDLE_NOISE_SHAPE: f32 = 0.25;
const PUDDLE_SOFTNESS: f32 = 0.12;
// Finer bends of the border, as on a trodden road: the period in metres of a reading of the puddles' noise, and how far
// it spans from its lowest to its highest as a share of the radius.
const PUDDLE_OUTLINE_TILE: f32 = 4.7;
const PUDDLE_OUTLINE_SHAPE: f32 = 0.3;
// Metres of a puddle's water plane above the ground at its site, the most depth its tint sees, the width of the damp
// ground past its rim as a share of its radius, and that ground's wetness on the engine's scale.
const PUDDLE_LEVEL: f32 = 0.03;
const PUDDLE_DEEPEST: f32 = 0.12;
const PUDDLE_HALO: f32 = 0.4;
const PUDDLE_HALO_WET: f32 = 0.25;
// Variation of the clear coat's coverage with the puddles' noise, for floating film and debris.
const PUDDLE_FILM: f32 = 0.15;
// Ranges over which the puddles differ across the level, smoothly over tens of metres so joined puddles show no seam:
// the water's roughness, from still to scummed; its murk, a factor on the depth the floor is seen through; and the
// waves' phase in tiles and strength. Then the periods in metres of the three noise readings.
const WATER_ROUGHNESS: vec2<f32> = vec2<f32>(0.02, 0.06);
const PUDDLE_MURK: vec2<f32> = vec2<f32>(0.6, 1.3);
const WAVE_PHASE: f32 = 0.5;
const WAVE_STRENGTH: vec2<f32> = vec2<f32>(0.6, 1.4);
const VARIATION_TILES: vec3<f32> = vec3<f32>(37.0, 53.0, 43.0);
// Gusts, patches of stronger wind that drift downwind (`wet.drift`): the periods in metres of two readings of the
// regional noise, the second drifting half as fast, and the factors on the calm waves and on the rain rings from a lull
// to the strongest gust.
const GUST_TILES: vec2<f32> = vec2<f32>(70.0, 29.0);
const GUST_WAVES: vec2<f32> = vec2<f32>(0.3, 1.9);
const GUST_RINGS: vec2<f32> = vec2<f32>(0.8, 1.2);
// The water's roughness at a shore, that of the film beside it (`WET_GLOSS_MOST`), and the share of its clear coat lost
// there. Then the wetness of waterlogged ground, past the soaked ground's 1.
const SHORE_ROUGHNESS: f32 = 0.05;
const SHORE_COAT: f32 = 0.3;
const WATERLOGGED: f32 = 1.4;
// Most slope the ripples add to a puddle's normal; stronger ones make the water look like foil.
const RIPPLE_BEND_MOST: f32 = 0.08;
// Tilt built into the water's wave map, which the water shader expects and a puddle removes to lie level on average.
const WAVE_TILT: vec2<f32> = vec2<f32>(-0.105, -0.104);
// Least length of a filtered normal used as a divisor for its lost variance.
const TOKSVIG_LEAST: f32 = 0.05;

// Metres a point may differ from its site's height and still be in its water, on top of the tolerance of the placing
// (`SITE_LEVEL`), so a stone or a post in a puddle stays dry.
const PUDDLE_DEPTH: f32 = 0.15;

// Water in terrain's marched relief: the share of the relief's depth that full puddles flood, the part of it that the
// driest stretches keep by the puddles' noise, and the metres of water in the deepest hollow.
const RELIEF_FLOODED: f32 = 0.4;
const RELIEF_DRY_REGIONS: f32 = 0.35;
const RELIEF_WATER_DEPTH: f32 = 0.03;
// Depths in metres between which a hollow's water comes to stand over the ground's grains, and the share of it that
// shows as open water below and above them. Shallower water is a film the grains break, part water and part wet ground.
const STANDING_DEPTH: vec2<f32> = vec2<f32>(0.003, 0.012);
const STANDING_SHARE: vec2<f32> = vec2<f32>(0.35, 0.8);
// Waterline of a site puddle in the relief, so its shore follows the hollows: the share of its radius over which it rises
// by the relief's depth, and how high it stands at the rim and how deep unmarched ground lies, as shares of that depth.
const SITE_RELIEF_SHORE: f32 = 0.8;
const SITE_RELIEF_RIM: f32 = 0.3;
const SITE_UNMARCHED_SINK: f32 = 0.65;
// Grains and clods the height map is too coarse for, which break a waterline: the period in metres of a reading of the
// puddles' noise, and how far it spans from its lowest to its highest as a share of the relief's depth. Then the least
// fill of a hollow by the noise of its place.
const GRAIN_TILE: f32 = 0.53;
const GRAIN_RISE: f32 = 0.24;
const HOLLOW_LEAST_FILL: f32 = 0.35;
// Share of a hollow's water hidden where the relief cuts its reflection, and the relief depth below its clearance over
// which that sets in. Then the metres a point may be under the level surface's highest lowest around it and still be
// the topmost surface.
const HOLLOW_HIDDEN: f32 = 0.85;
const HOLLOW_SOFT: f32 = 0.08;
const PUDDLE_TOP: f32 = 0.25;
// Metres around a covered point at which the open sky is looked for, and the number of points. Rain still pools under a
// pipe or a beam narrower than twice that, but not under a bridge's deck.
const OPEN_REACH: f32 = 2.5;
const OPEN_TAPS: u32 = 8u;
// Range of the larger sideways part of a face's normal over which its relief stops holding water, as in Screen Space
// Shaders' terrain: all up to `RELIEF_LEVEL.x` (about 1.3 degrees), none from `RELIEF_LEVEL.y` (about 5.7), linear
// between. On a pitch the water drains.
const RELIEF_LEVEL: vec2<f32> = vec2<f32>(0.023, 0.1);
// Gain of the relief's water with its depth over the waterline, as in Screen Space Shaders' terrain: whole at a quarter
// of the relief's depth, so a hollow's shallow edge fades in.
const RELIEF_RAMP: f32 = 4.0;

// Returns how level a face is for its relief to hold water (`RELIEF_LEVEL`), from 0 to 1, and 0 for one facing down.
fn relief_levelness(face: vec3<f32>) -> f32 {
  let levelness: f32 = saturate((RELIEF_LEVEL.y - max(abs(face.x), abs(face.z))) / (RELIEF_LEVEL.y - RELIEF_LEVEL.x));

  return select(0.0, levelness, face.y > 0.0);
}

// Returns the tilt of one layer of rain rings, with the variance its filtering lost in `z`. A texel holds a ring's
// arrival, direction and clock; `setup` is the speed, the strength and the number of rings a ripple spreads. Over a
// footprint of many rings the directions average shorter, and the lost length becomes roughness (Toksvig).
fn ripple_layer(texel: vec4<f32>, setup: vec3<f32>) -> vec3<f32> {
  let direction: vec2<f32> = texel.yz * 2.0 - 1.0;
  let moment: f32 = fract(texel.w + wet.time * setup.x);
  let age: f32 = moment - 1.0 + texel.x;
  let rings: f32 = clamp(age * setup.z, 0.0, 4.0);
  let height: f32 = saturate(0.7 - moment) * texel.x * sin(rings * 3.141592) * smoothstep(4.0, 0.0, rings) * setup.y;
  let kept: f32 = length(direction);

  return vec3<f32>(direction * height, height * height * max(1.0 - kept, 0.0) / max(kept, TOKSVIG_LEAST));
}

// Change of a ground position per pixel across and down, for filtering the maps.
struct PlaceGradients {
  across: vec2<f32>,
  down: vec2<f32>,
};

// Returns the tilt of three layers of rain rings at a position in `xy`, fading out at `RIPPLE_REACH` metres, with its
// lost variance in `z`.
fn rain_ripples(place: vec2<f32>, gradients: PlaceGradients, setup: vec3<f32>, distance: f32) -> vec3<f32> {
  let near: f32 = RIPPLE_REACH - distance;

  if (near < 0.0) {
    return vec3<f32>(0.0);
  }

  let first: vec4<f32> = textureSampleGrad(ripples, wet_sampler, place, gradients.across, gradients.down);
  let second: vec4<f32> = textureSampleGrad(ripples, wet_sampler, place * 0.61 + RIPPLE_LAYER_OFFSETS.xy,
    gradients.across * 0.61, gradients.down * 0.61);
  let third: vec4<f32> = textureSampleGrad(ripples, wet_sampler, place * 0.87 + RIPPLE_LAYER_OFFSETS.zw,
    gradients.across * 0.87, gradients.down * 0.87);
  let summed: vec3<f32> = ripple_layer(first, vec3<f32>(RIPPLE_LAYER_SPEEDS.x * setup.x, setup.yz)) +
    ripple_layer(second, vec3<f32>(RIPPLE_LAYER_SPEEDS.y * setup.x, setup.yz)) +
    ripple_layer(third, vec3<f32>(RIPPLE_LAYER_SPEEDS.z * setup.x, setup.yz));
  let fade: f32 = near / RIPPLE_REACH;

  return vec3<f32>(clamp(summed.xy * fade, vec2<f32>(-1.0), vec2<f32>(1.0)), summed.z * fade * fade);
}

// Metres on each side at which the ground's slope under a puddle is read, past its bumps, and the texels on each side
// over which the lowest map takes its lowest (`LOWEST_REACH` in `frame/puddle_sites.wgsl`).
const GROUND_SPAN: f32 = 1.5;
const LOWEST_REACH: f32 = 1.0;

// Returns the level surface's lowest height at a world position, bilinear and clamped to the map's edge. The texels are
// half a metre, so a nearest read would show their squares.
fn lowest_at(place: vec2<f32>) -> f32 {
  let size: f32 = wet.surface_shape.x;
  let uv: vec2<f32> = clamp((place - wet.surface.xy) / (wet.surface.z * 2.0) + 0.5, vec2<f32>(0.0), vec2<f32>(1.0));
  let at: vec2<f32> = uv * size - 0.5;
  let base: vec2<f32> = floor(at);
  let share: vec2<f32> = at - base;
  let last: vec2<i32> = vec2<i32>(i32(size) - 1);
  let low: vec2<i32> = clamp(vec2<i32>(base), vec2<i32>(0), last);
  let high: vec2<i32> = clamp(vec2<i32>(base) + 1, vec2<i32>(0), last);
  let top: f32 = mix(textureLoad(surface_lowest, low, 0).x, textureLoad(surface_lowest, vec2<i32>(high.x, low.y), 0).x,
    share.x);
  let bottom: f32 = mix(textureLoad(surface_lowest, vec2<i32>(low.x, high.y), 0).x,
    textureLoad(surface_lowest, high, 0).x, share.x);

  return mix(top, bottom, share.y);
}

// Returns the world normal of the face at a pixel from its depth's slope across the screen, towards the eye and without
// the bumps.
fn facing_normal(world: vec3<f32>) -> vec3<f32> {
  let crossed: vec3<f32> = cross(dpdx(world), dpdy(world));
  let normal: vec3<f32> = crossed / max(length(crossed), 1e-12);

  return select(normal, -normal, dot(normal, camera.position.xyz - world) < 0.0);
}

// Returns the ground's fall over `GROUND_SPAN` along an axis from its fall on each side (minmod): the lesser where both
// agree in sign, else zero. A slope falls on both sides, while a pipe on one side, a ridge or a hollow reads as level.
// It is continuous, so the water's plane never tips along a line.
fn ground_fall(before: f32, after: f32) -> f32 {
  return select(0.0, sign(before) * min(abs(before), abs(after)), before * after > 0.0);
}

// Returns the ground's up at a world position from the lowest heights `GROUND_SPAN` metres to each side. A site
// puddle's water lies along this slope, so that rising ground beyond it runs beside its reflection and not across it.
fn ground_up(world: vec3<f32>) -> vec3<f32> {
  let here: f32 = lowest_at(world.xz);
  let across: f32 = ground_fall(lowest_at(world.xz - vec2<f32>(GROUND_SPAN, 0.0)) - here,
    here - lowest_at(world.xz + vec2<f32>(GROUND_SPAN, 0.0)));
  let down: f32 = ground_fall(lowest_at(world.xz - vec2<f32>(0.0, GROUND_SPAN)) - here,
    here - lowest_at(world.xz + vec2<f32>(0.0, GROUND_SPAN)));

  return normalize(vec3<f32>(across, GROUND_SPAN, down));
}

// Returns how open to the rain a ground point is, from 0 to 1: 1 where it is the topmost surface, else twice the share
// of the points `OPEN_REACH` around it, on the ground's plane, that are. The point's own column alone would cut a puddle
// along the footprint of a pipe high above.
fn sky_open(world: vec3<f32>) -> f32 {
  if (is_topmost(world)) {
    return 1.0;
  }

  let up: vec3<f32> = ground_up(world);
  var open: f32 = 0.0;

  for (var tap: u32 = 0u; tap < OPEN_TAPS; tap++) {
    let turn: f32 = 6.2831853 * f32(tap) / f32(OPEN_TAPS);
    let offset: vec2<f32> = vec2<f32>(cos(turn), sin(turn)) * OPEN_REACH;
    let plane: f32 = world.y - dot(up.xz, offset) / max(up.y, 0.1);

    open += select(0.0, 1.0, lowest_at(world.xz + offset) < plane + PUDDLE_TOP);
  }

  return saturate(2.0 * open / f32(OPEN_TAPS));
}

// Returns whether a point is the level's topmost surface, by the lowest heights around it.
fn is_topmost(world: vec3<f32>) -> bool {
  let uv: vec2<f32> = (world.xz - wet.surface.xy) / (wet.surface.z * 2.0) + 0.5;

  if (any(uv < vec2<f32>(0.0)) || any(uv >= vec2<f32>(1.0))) {
    return false;
  }

  let at: vec2<i32> = vec2<i32>(uv * wet.surface_shape.x);
  let last: vec2<i32> = vec2<i32>(i32(wet.surface_shape.x) - 1);
  var highest: f32 = -1e9;

  for (var corner: u32 = 0u; corner < 4u; corner++) {
    let offset: vec2<i32> = vec2<i32>(i32(corner & 1u), i32(corner >> 1u));

    highest = max(highest, textureLoad(surface_lowest, clamp(at + offset, vec2<i32>(0), last), 0).x);
  }

  return world.y > highest - PUDDLE_TOP;
}

// Puddles at a point: its share of a puddle, the water's depth in metres, its share of the ground a puddle dampens, the
// up of the water's plane, its distance from the site as a share of the radius (1 at the rim), and that radius in
// metres.
struct SitePuddle {
  inside: f32,
  depth: f32,
  halo: f32,
  up: vec3<f32>,
  rim: f32,
  radius: f32,
};

// Distances from a site, in cells, between which the ground it dampens ends: short of the nearest site that the search
// about a point can miss.
const SITE_FOUND: vec2<f32> = vec2<f32>(0.9, 1.05);
// The ground past every puddle.
const NO_PUDDLE: SitePuddle = SitePuddle(0.0, 0.0, 0.0, vec3<f32>(0.0, 1.0, 0.0), 1.0 + PUDDLE_HALO, 1.0);

// Finds the puddles at a point, from this frame's puddles in its cell and the eight around it. Each is a blob turned
// and stretched by its site's hash, with a soft rim, within the height band that the placing allows. `border` moves the
// edge by a share of the radius, and `footprint`, the metres per pixel, widens the softness so a far border does not
// shimmer.
//
// The water is one plane per puddle, `PUDDLE_LEVEL` above the ground at the site and along the ground's up there, so it
// does not step with the map's texels. The site's height comes from the lowest map, which is under sloped ground by
// half its window times the slope, and is corrected for it. The plane's height above the ground is the depth for the
// tint only.
//
// Overlapping puddles are one water: the most of their cover and depth, the rim of the one the point is deepest in, and
// their ups blended by how deep it is in each, so no shore cuts into another puddle.
fn site_puddle(world: vec3<f32>, border: f32, footprint: f32) -> SitePuddle {
  let cell: f32 = wet.surface_shape.z;
  let cells: f32 = floor(wet.surface.z * 2.0 / cell);
  let corner: vec2<f32> = wet.surface.xy - wet.surface.z;
  let origin: vec2<f32> = site_origin(corner, cell);
  // The point's cell in the sites' map.
  let at: vec2<f32> = floor(world.xz / cell) - origin;
  let texel: f32 = wet.surface.z * 2.0 / wet.surface_shape.x;
  var puddle: SitePuddle = NO_PUDDLE;
  var ups: vec3<f32> = vec3<f32>(0.0);

  for (var y: i32 = -1; y <= 1; y++) {
    for (var x: i32 = -1; x <= 1; x++) {
      let near: vec2<f32> = at + vec2<f32>(f32(x), f32(y));

      if (any(near < vec2<f32>(0.0)) || any(near >= vec2<f32>(cells))) {
        continue;
      }

      let site: vec4<f32> = textureLoad(puddles, vec2<i32>(near), 0);

      if (site.w <= 0.0 || length(world.xz - site.xy) > site.w * 2.0) {
        continue;
      }

      let hash: vec3<f32> = site_hash(origin + near);
      let turn: f32 = hash.y * 6.2831853;
      let across: vec2<f32> = vec2<f32>(cos(turn), sin(turn));
      let offset: vec2<f32> = world.xz - site.xy;
      let stretched: vec2<f32> = vec2<f32>(dot(offset, across), dot(offset, vec2<f32>(-across.y, across.x))) /
        vec2<f32>(1.0, mix(1.0, 1.0 / PUDDLE_STRETCH, hash.z));
      let distance: f32 = length(stretched) / site.w + border;
      let softness: f32 = max(PUDDLE_SOFTNESS, 1.5 * footprint / site.w);
      let band: f32 = PUDDLE_DEPTH + SITE_LEVEL.x + SITE_LEVEL.y * site.w;
      let seated: f32 = 1.0 - smoothstep(band * 0.75, band, abs(world.y - site.z));
      let inside: f32 = (1.0 - smoothstep(1.0 - softness, 1.0, distance)) * seated;
      let halo: f32 = (1.0 - smoothstep(1.0, 1.0 + PUDDLE_HALO, distance)) * seated *
        smoothstep(cell * SITE_FOUND.y, cell * SITE_FOUND.x, length(offset));

      puddle.halo = max(puddle.halo, halo);

      if (halo > 0.0) {
        if (distance < puddle.rim) {
          puddle.rim = distance;
          puddle.radius = site.w;
        }

        // The water's plane, through the ground at the site and along its up.
        let up: vec3<f32> = ground_up(vec3<f32>(site.x, site.z, site.y));
        let under: f32 = (LOWEST_REACH + 0.5) * texel * (abs(up.x) + abs(up.z)) / up.y;
        let lift: f32 = site.z + under + PUDDLE_LEVEL * wet.puddle_state.y - dot(up.xz, offset) / up.y - world.y;

        puddle.inside = max(puddle.inside, inside);
        puddle.depth = max(puddle.depth, clamp(lift, 0.0, PUDDLE_DEEPEST * wet.puddle_state.y) * inside);
        ups += up * halo * max(1.0 - distance, 0.05);
      }
    }
  }

  if (puddle.halo > 0.0) {
    puddle.up = normalize(ups);
  }

  return puddle;
}

// Returns the puddles' variation at a position in the engine's axes, each from 0 to 1: roughness in `x`, murk in `y`,
// and the waves' phase and strength in `z`.
fn puddle_variation(place: vec2<f32>) -> vec3<f32> {
  return vec3<f32>(
    textureSampleLevel(puddle_noise, wet_sampler, place / VARIATION_TILES.x + vec2<f32>(0.13, 0.71), 0.0).r,
    textureSampleLevel(puddle_noise, wet_sampler, place.yx / VARIATION_TILES.y + vec2<f32>(0.59, 0.27), 0.0).r,
    textureSampleLevel(puddle_noise, wet_sampler, vec2<f32>(place.x, -place.y) / VARIATION_TILES.z + 0.43, 0.0).r,
  );
}

// Returns the wind's gust at a position in renderer space, from 0 in a lull to 1.
fn gustiness(place: vec2<f32>) -> f32 {
  let drift: vec2<f32> = wet.drift.xy;
  let broad: f32 = textureSampleLevel(puddle_noise, wet_sampler, (place - drift) / GUST_TILES.x + 0.21, 0.0).r;
  let fine: f32 =
    textureSampleLevel(puddle_noise, wet_sampler, (place.yx - drift.yx * 0.5) / GUST_TILES.y + 0.67, 0.0).r;

  return smoothstep(0.35, 0.75, broad * 0.7 + fine * 0.3);
}

// Returns the gloss that `reflection_roughness` reads back as a water roughness.
fn water_gloss(roughness: f32) -> f32 {
  let glassy: f32 = 1.0 - sqrt(roughness);

  return glassy * glassy;
}

// Ripples of a puddle: the view space bend of its normal, scaled by the share of the ground the water levels, and the
// variance of the tilt lost to the maps' filtering.
struct PuddleRipples {
  bent: vec3<f32>,
  spread: f32,
}

// Returns a puddle's ripples at `place`: calm waves, two scrolls of the normal map at the position's own `phase`, and
// the rain's rings, both stronger in a gust at `ground`. The rings are the refractive drops' own where those are drawn,
// and the maps' elsewhere. Within the drops' square the maps' also cover water outside a site's puddle (`sited` is the
// point's share of one), such as a relief's hollows, where the drops leave no rings.
fn puddle_ripples(place: vec2<f32>, gradients: PlaceGradients, phase: f32, ground: vec2<f32>, distance: f32,
  puddle: f32, sited: f32) -> PuddleRipples {
  let pace: f32 = wet.drift.z;
  let uv: vec2<f32> = place / PUDDLE_RIPPLE_TILE;
  let waves: vec2<f32> = uv + (phase - 0.5) * WAVE_PHASE;
  let across: vec2<f32> = gradients.across / PUDDLE_RIPPLE_TILE;
  let down: vec2<f32> = gradients.down / PUDDLE_RIPPLE_TILE;
  // Calm waves from two filtered reads of the map, without its built-in tilt. The length that filtering took off the
  // normals becomes variance.
  let first: vec3<f32> = textureSampleGrad(puddle_normal, wet_sampler, waves + vec2<f32>(0.0, pace), across, down)
    .xyz * 2.0 - 1.0 - vec3<f32>(WAVE_TILT, 0.0);
  let second: vec3<f32> = textureSampleGrad(puddle_normal, wet_sampler, waves - vec2<f32>(0.33, pace), across, down)
    .xyz * 2.0 - 1.0 - vec3<f32>(WAVE_TILT, 0.0);
  let kept_length: f32 = 0.5 * (length(first) + length(second));
  let gust: f32 = gustiness(ground);
  let calm_scale: f32 = saturate(0.05 + saturate(wet.density * 1.5) * 0.1) * 0.666 *
    mix(WAVE_STRENGTH.x, WAVE_STRENGTH.y, phase) * mix(GUST_WAVES.x, GUST_WAVES.y, gust);
  let drop_scale: f32 = wet.density * 3.0 * wet.puddles.w * PUDDLE_RIPPLE_SHARE * 0.15 *
    mix(GUST_RINGS.x, GUST_RINGS.y, gust);
  let drops: vec3<f32> = rain_ripples(uv * 1.3, PlaceGradients(across * 1.3, down * 1.3), vec3<f32>(RIPPLE_PACE, 1.0, 10.0),
    distance);
  let rings: RainRings = read_rain_rings(rain_rings, wet_sampler,
    RainRingsSetup(wet.rings.x, wet.rings.y, wet.rings_aim.xy), camera.position.xz, ground, gradients.across,
    gradients.down);
  let ring_scale: f32 = RINGS_STRENGTH * wet.rings.z * wet.puddles.w * PUDDLE_RIPPLE_SHARE * 0.15 *
    mix(GUST_RINGS.x, GUST_RINGS.y, gust) * rings.share;
  let map_scale: f32 = drop_scale * select(1.0, (1.0 - sited) * rings.seen, wet.rings.x > 0.0);
  let tilt: vec2<f32> = 0.5 * (first.xy + second.xy) * calm_scale + drops.xy * map_scale +
    rings.tilt * vec2<f32>(1.0, -1.0) * ring_scale;
  // Limit the bend, but keep the whole tilt's variance, since what the limit takes off is roughness too.
  let bend: vec2<f32> = tilt * min(1.0, RIPPLE_BEND_MOST / max(length(tilt), 1e-4)) * puddle;
  let spread: f32 = calm_scale * calm_scale * max(1.0 - kept_length, 0.0) / max(kept_length, TOKSVIG_LEAST) +
    map_scale * map_scale * drops.z + ring_scale * ring_scale * rings.variance;

  return PuddleRipples((camera.view * vec4<f32>(bend.x, 0.0, -bend.y, 0.0)).xyz, spread);
}

// Output of the puddled wetting:
// - `patched`, for the light target as in the engine's patch: the packed normal, levelled and rippled by a puddle, in
//   `xy`, the gloss added by the wetness and a puddle's water in `z`, and the wetness that darkens in `w`.
// - `surface`, the wet surface: the coverage of a puddle's clear coat, scaled by floating film; the share of a puddle;
//   the water's depth in metres, from which a reflection's ray leaves and by which the water darkens; and the variance
//   of the ripples' tilt, which roughens the reflection.
// - `reach`: the gloss the lights leave out, the water's share of the gloss, the whole gain, and, where the reflections
//   trace, how far rain has wetted the surface.
struct WetPatchTargets {
  @location(0) patched: vec4<f32>,
  @location(1) surface: vec4<f32>,
  @location(2) reach: vec4<f32>,
};

// Writes the engine's wetting of every surface, without its splashes, and this frame's puddles laid over level, open
// ground, each a rippling layer of water. The reflections traced over the wet gloss give the rest of the wet look.
@fragment
fn fs_wet_patch_puddled(in: FullscreenVarying) -> WetPatchTargets {
  let texel: vec2<i32> = vec2<i32>(in.clip.xy);
  let depth: f32 = textureLoad(depth_target, texel, 0);

  if (depth <= 0.0) {
    discard;
  }

  let marks: f32 = textureLoad(material_target, texel, 0).a;
  let is_terrain: bool = has_gbuffer_flag(marks, GBUFFER_FLAG_TERRAIN);
  // Depth of the marched relief here, zero where none is marched, and the depth below its top down to which the water's
  // reflection clears it, 1 where none is marched.
  let relief: vec2<f32> = textureLoad(relief_target, texel, 0).rg;
  let sink: f32 = relief.r;
  let clearance: f32 = 1.0 - relief.g;
  let albedo: vec4<f32> = textureLoad(albedo_target, texel, 0);
  let gloss: f32 = albedo.a;
  var normal: vec3<f32> = normalize(octahedral_decode(textureLoad(normal_target, texel, 0).xy));
  let position: vec3<f32> = camera_view_position(in.clip.xy, depth);
  let size: vec2<f32> = camera.viewport.xy;
  let ndc: vec2<f32> = vec2<f32>(in.clip.x / size.x * 2.0 - 1.0, 1.0 - in.clip.y / size.y * 2.0);
  let world: vec3<f32> = camera_unproject(ndc, depth);
  let rotation: mat3x3<f32> = transpose(mat3x3<f32>(camera.view[0].xyz, camera.view[1].xyz, camera.view[2].xyz));
  let world_normal: vec3<f32> = normalize(rotation * normal);
  // The engine's axes, with `z` negated.
  let place: vec3<f32> = vec3<f32>(world.x, world.y, -world.z);
  let distance: f32 = -position.z;
  let gradients: PlaceGradients = PlaceGradients(dpdx(place.xz), dpdy(place.xz));
  let footprint: f32 = max(length(gradients.across), length(gradients.down));
  let brightness: f32 = dot(albedo.rgb, vec3<f32>(0.33));
  // Under the level's water the ground is as dark as the wettest.
  let under: f32 = under_water(world);
  let is_traced: bool = wet.reach.x > 0.5;
  let darkening_under: f32 = darkening_wetness(1.0, brightness, gloss, is_traced);

  // Past every wetting's reach, keep the drawn normal, with no gloss or puddle, and darken only under the level's
  // water.
  if (distance >= wet_limit()) {
    return WetPatchTargets(
      vec4<f32>(octahedral_encode(normalize(normal)), 0.0, darkening_under * under),
      vec4<f32>(0.0),
      vec4<f32>(0.0),
    );
  }

  let reached: f32 = rain_reached(world, world_normal, in.clip.xy);
  // The engine's splashes are rings all over the ground, which shimmer in its bumps. Here only a drop that lands in
  // water leaves a ring.
  let wetting: EngineWetting = engine_wetting(position, world, world_normal, reached, false);
  // The wetness, also weighted by the albedo's brightness, and those that darken the surface and raise its gloss.
  var wetness: f32 = surface_wetness(wetting, reached, world, world_normal, position, sink);
  let soaked: f32 = wetness * brightness;
  var darkening: f32 = darkening_wetness(wetness, soaked, gloss, is_traced);
  var glossing: f32 = glossing_wetness(wetness, soaked, marks);
  var water: vec3<f32> = wetting.bent;
  var variance: f32 = 0.0;

  // Puddles where the placing put them this frame, faded out at the end of the puddle distance.
  var puddle: f32 = 0.0;
  var floating: f32 = 1.0;
  var lift: f32 = 0.0;
  var water_roughness: f32 = WATER_ROUGHNESS.x;

  // Site puddles form on terrain alone, as far as it is open to the sky (`sky_open`). The ground's slope does not limit
  // them, since the placing already found the site level.
  //
  // Relief fills as far as the drawn face, without its bumps, is level (`RELIEF_LEVEL`). The level surface's map would
  // not do, since it holds what stands above the ground, such as a bridge's deck over an embankment. A steep parallax
  // surface (asphalt, a slab, a floor) takes water in its relief alone, where it is level and the rain reaches it.
  let face: vec3<f32> = facing_normal(world);
  let is_ground: bool = is_terrain;
  let is_relief_face: bool =
    !is_terrain && has_gbuffer_flag(marks, GBUFFER_FLAG_RELIEF) && relief_levelness(face) > 0.0 && reached > 0.0;

  if ((is_ground || is_relief_face) && wet.puddle_state.y > 0.0 && length(position) < wet.puddle_state.x) {
    let noise: f32 = textureSampleGrad(puddle_noise, wet_sampler, place.xz / PUDDLE_TILE,
      gradients.across / PUDDLE_TILE, gradients.down / PUDDLE_TILE).r;
    let edge: f32 = textureSampleGrad(puddle_noise, wet_sampler, place.zx / PUDDLE_EDGE_TILE + 0.37,
      gradients.across.yx / PUDDLE_EDGE_TILE, gradients.down.yx / PUDDLE_EDGE_TILE).r;
    let fade: f32 = puddle_drawn(length(position), wet.puddle_state.x);
    // A site is already on open ground, so its puddle ignores the rain cover, which reaches only some tens of metres.
    var found: SitePuddle = NO_PUDDLE;

    if (is_ground) {
      let outline: f32 = textureSampleGrad(puddle_noise, wet_sampler, place.xz / PUDDLE_OUTLINE_TILE + 0.19,
        gradients.across / PUDDLE_OUTLINE_TILE, gradients.down / PUDDLE_OUTLINE_TILE).r;
      let border: f32 = (edge - 0.5) * PUDDLE_EDGE_SHAPE + (noise - 0.5) * PUDDLE_NOISE_SHAPE +
        (outline - 0.5) * PUDDLE_OUTLINE_SHAPE;

      found = site_puddle(world, border, footprint);
    }

    let variation: vec3<f32> = puddle_variation(place.xz);
    // Water fills the hollows of a marched relief to a level set by the puddles' fill and noise. A site puddle's water
    // stands low in the relief at its rim, higher farther in and lower outside, so its shore follows the hollows.
    let marched: f32 = select(0.0, relief_fade(camera.parallax.y, distance), any(relief > vec2<f32>(0.0)) &&
      wet.relief.x > 0.5);
    let rise: f32 = SITE_RELIEF_RIM + (1.0 - found.rim) / SITE_RELIEF_SHORE;
    let shore: f32 = saturate(rise);
    var grain: f32 = 0.0;

    if (marched > 0.0 || found.halo > 0.0) {
      grain = GRAIN_RISE * (textureSampleGrad(puddle_noise, wet_sampler, place.xz / GRAIN_TILE,
        gradients.across / GRAIN_TILE, gradients.down / GRAIN_TILE).r - 0.5);
    }

    // How far the ground lies under a site puddle's waterline, as a share of the relief's depth, and how much of that a
    // pixel covers.
    let submerged: f32 = mix(SITE_UNMARCHED_SINK, sink, marched) - 1.0 + rise - grain;
    let edges: PuddleShore = puddle_shore(submerged, footprint / (found.radius * SITE_RELIEF_SHORE));
    let flood: f32 = RELIEF_FLOODED * wet.puddle_state.y * mix(RELIEF_DRY_REGIONS, 1.0, smoothstep(0.25, 0.75, noise)) *
      mix(HOLLOW_LEAST_FILL, 1.0, smoothstep(0.35, 0.65, edge));
    let level: f32 = 1.0 - flood;
    // Grains stand out of the water as far as there is any, so hollows fill from nothing and drain to it.
    let flooded: f32 = sink - level - grain * (1.0 - shore) * flood / RELIEF_FLOODED;
    let relief_water: f32 = saturate(flooded * RELIEF_RAMP) * marched * relief_levelness(face) *
      select(reached, 1.0, is_ground);
    let relief_depth: f32 = saturate(flooded) * RELIEF_WATER_DEPTH * marched;
    let standing: f32 = smoothstep(STANDING_DEPTH.x, STANDING_DEPTH.y, relief_depth);
    // Share of the hollow's water that shows as open water, all of it inside a site puddle.
    let relief_open: f32 = relief_water * mix(mix(STANDING_SHARE.x, STANDING_SHARE.y, standing), 1.0, shore);
    let site_water: f32 = found.inside * edges.open;
    let site_level: f32 = found.halo * edges.levelled;
    let is_relief: bool = relief_open > site_water;
    let rim: f32 = 1.0 - select(edges.deep, standing, is_relief);
    // Water over ground that stands above the puddle's plane is still as deep as the plane is over its site.
    let site_depth: f32 = max(found.depth, PUDDLE_LEVEL * wet.puddle_state.y * found.inside) * edges.deep;
    let depth: f32 = max(site_depth, relief_depth);
    let damp_share: f32 = found.halo * edges.soaked;
    var open: f32 = fade;

    puddle = max(site_water, relief_open);

    // Only where a puddle wets the ground, since looking for the open sky reads the level surface dozens of times.
    if (is_ground && max(puddle, damp_share) > 0.0) {
      open *= sky_open(world);
    }

    // Water below the relief's clearance mirrors the hollow's far side, not the sky, and shades as wet ground. The
    // reflections trace a scene without the marched relief, so a hollow would otherwise reflect the open sky as a white
    // spot at a grazing angle.
    let water_level: f32 = select(1.0 - shore, level, is_relief);
    let kept: f32 = open * (1.0 - HOLLOW_HIDDEN * smoothstep(0.0, HOLLOW_SOFT, water_level - clearance) * marched);

    puddle *= kept;

    // Share of the ground the water levels, its broken film included.
    let levelled: f32 = max(site_level, relief_water) * kept;

    lift = min(depth * mix(PUDDLE_MURK.x, PUDDLE_MURK.y, variation.y), PUDDLE_DEEPEST * wet.puddle_state.y);
    floating = (1.0 - PUDDLE_FILM * noise) * (1.0 - SHORE_COAT * rim);
    water_roughness = mix(mix(WATER_ROUGHNESS.x, WATER_ROUGHNESS.y, variation.x), SHORE_ROUGHNESS, rim);

    // Damp ground about a site puddle, waterlogged at its shore, where a film smooths it.
    let damp: f32 = damp_share * open;
    let filmed: f32 = found.halo * edges.filmed * kept;

    darkening = max(darkening, darkening_wetness(WATERLOGGED * damp, PUDDLE_HALO_WET * damp, gloss, is_traced));
    wetness = max(wetness, damp);
    glossing = max(glossing, select(PUDDLE_HALO_WET * damp, filmed, is_traced));

    // The ground between a film's open water stays soaked, though the level around it has dried.
    if (is_traced) {
      darkening = max(darkening, darkening_wetness(levelled, 0.0, gloss, true));
      wetness = max(wetness, levelled);
    }

    if (levelled > 0.0) {
      let ripples: PuddleRipples = puddle_ripples(place.xz, gradients, variation.z, world.xz, distance, levelled,
        found.inside);

      // A site puddle's water lies along its one plane, and relief water lies level, blended by the site puddle's share
      // of the levelling. Following the slope at each pixel would fold the relief's water where the slope bends, and a
      // folded mirror shows the sun twice.
      let level_up: vec3<f32> = normalize(mix(vec3<f32>(0.0, 1.0, 0.0), found.up,
        saturate(site_level / max(max(site_level, relief_water), 1e-4))));

      normal = normalize(mix(normal, (camera.view * vec4<f32>(level_up, 0.0)).xyz, levelled));
      water = water * (1.0 - levelled) + ripples.bent;
      variance = ripples.spread * levelled * levelled;
    }
  }

  // Ground under the level's water is soaked, but has no sheen, puddle or traced reflection: the water pass reflects at
  // its own surface.
  puddle *= 1.0 - under;
  lift *= 1.0 - under;
  variance *= 1.0 - under;
  wetness = mix(wetness, 1.0, under);
  darkening = mix(darkening, darkening_under, under);
  glossing *= 1.0 - under;

  // Gloss gained: the engine's, limited below a mirror, or a puddle's water's.
  let wet_gain: f32 = min(glossing * select(0.8, 1.0, wet.is_extended > 0.5), max(WET_GLOSS_MOST - gloss, 0.0));
  let water_glossed: f32 = water_gloss(water_roughness);
  let glossed: f32 = mix(wet_gain, water_glossed - gloss, puddle);
  // The water's share of the gloss, where the reflections trace and give the water its sky and the sun's glint.
  let water_share: f32 = select(0.0, water_glossed * puddle, is_traced);

  return WetPatchTargets(
    vec4<f32>(octahedral_encode(normalize(normal + water)), glossed, darkening),
    vec4<f32>(puddle * floating, puddle, lift, variance),
    vec4<f32>(reach_gloss(wet_gain, wetting.wetness, brightness, gloss) * (1.0 - puddle), water_share,
      max(glossed, 0.0), select(0.0, wetness, is_traced)),
  );
}

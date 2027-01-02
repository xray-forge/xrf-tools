#import "common/camera"
#import "common/scene_light"
#import "common/display_transform"
#import "common/hmodel"
#import "common/rain_shadow_map"

// Rain of `dxRainRender`, drawn over the finished scene and tested against its depth. Each streak is a quad and each
// splash a copy of its model, placed by a stateless form of `Born` and `RenewItem`: a streak falls repeatedly, at its
// own speed, in a column of a square that wraps around the camera, and splashes where the cover under the column
// stands. It is hidden from where its slanted path meets a cover before that (`is_from_sky`).
//
// The uniform gives the fall's shape: the extended engine's for both kinds of drop, with the refractive ones shaped as
// in Screen Space Shaders (`ssfx_rain_1`, `drops_setup`). Refractive streaks draw after the temporal resolve, over a
// copy of its image, so no history carries them. Where one lands it leaves a ring in the rain's rings, a top-down tile
// of the level that repeats.

// The rain, its cover, the streak and splash textures, and the splash's model in renderer space (position, then
// coordinate per vertex). For the refractive drops: the displayed image blurred at a small size, their maps and
// sampler, the depth, the light, the lighting and the exposure.
#import "generated/frame/rain"
#import "common/math"
#import "common/luminance"
#import "common/puddle_site"

// `particles_time`: duration of a splash in seconds.
const SPLASH_TIME: f32 = 0.3;

// `effects_rain.ps`: how far a drop bends the scene behind it, in screen widths, before its refraction setting.
const DROP_BEND: f32 = 0.0125;

// Metres from the eye over which a refractive drop fades in; a nearer one would cover much of the screen as a soft
// pillar.
const NEAR_FADE: vec2<f32> = vec2<f32>(0.5, 2.0);

// Henyey-Greenstein asymmetry of a drop's scattering of the sun, and the share of the sun it scatters. Water scatters
// mostly forward, so rain against the sun glows.
const SUN_ASYMMETRY: f32 = 0.5;
const SUN_SCATTER: f32 = 0.1;

// Least share of its length and width a refractive streak is drawn at; each fall picks between it and 1.
const STREAK_LEAST: vec2<f32> = vec2<f32>(0.6, 0.75);

// Scale of a refractive splash as it lands; it opens to full size as it fades.
const SPLASH_OPENING: f32 = 0.6;

// Share of a refractive splash shown on water, where the rings already show the landing and a grey crown would stand
// out.
const SPLASH_ON_WATER: f32 = 0.35;

// Ring left by a refractive drop, at its designed size (`rain.fall.w` scales it): its duration in seconds, the front's
// starting radius in metres and speed in metres per second, the wavelength in metres, and the wavelengths in the train
// behind the front.
const RING_TIME: f32 = 0.7;
const RING_START: f32 = 0.01;
const RING_SPEED: f32 = 0.35;
const RING_WAVE: f32 = 0.07;
const RING_TRAIN: f32 = 2.0;

// Metres a landing may stand outside a puddle site's height band and still count as in its puddle, since the rain's
// cover is coarser than the sites.
const RING_SLACK: f32 = 0.15;

// Landing time of a fall that ends before it reaches the cover.
const NEVER_LANDS: f32 = 1e9;

// Most rings of far cells around the near square, more than the widest square needs.
const FAR_RINGS_MOST: u32 = 8u;

// Vertices of a near drop's rings (`vs_ring`, `RainPass::RING_VERTICES`): the rings of this fall and the last, each
// copied four times around the tile as a quad of two triangles.
const RING_VERTICES: u32 = 48u;

// Share of its period at which a refractive drop lands. The rest is a wait before it falls again; the extended engine
// respawns a drop as it lands.
const REFRACTIVE_LANDING: f32 = 0.85;

// Metres above the treeless surface at which a landing counts as on foliage, where a refractive drop leaves no splash
// or ring. The rain shadow map holds the trees, which the extended engine's collision pick passes through.
const FOLIAGE_GAP: f32 = 1.0;

// Value of the distortion target where nothing distorts, `ViewTargets::NEUTRAL_DISTORTION`.
const NEUTRAL_DISTORTION: f32 = 127.0 / 255.0;

// Corners of a streak's quad as two triangles: `x` across it from -1 to 1, `y` from its tail at 0 to its head at 1.
const CORNERS: array<vec2<f32>, 6> = array<vec2<f32>, 6>(
  vec2<f32>(-1.0, 0.0), vec2<f32>(1.0, 0.0), vec2<f32>(-1.0, 1.0),
  vec2<f32>(-1.0, 1.0), vec2<f32>(1.0, 0.0), vec2<f32>(1.0, 1.0),
);

struct Fall {
  // Seed of the streak's random draws: its index for a near drop, its cell and index in it for a far one.
  key: u32,
  // Seconds into this fall, and the time of landing, `NEVER_LANDS` for none within the period.
  age: f32,
  landing: f32,
  direction: vec3<f32>,
  head: vec3<f32>,
  landed: vec3<f32>,
  // Whether it lands on foliage, above the treeless surface, which neither splashes nor rings.
  is_on_foliage: bool,
  // Whether it lands on the level's water instead of the cover, and whether it is a near drop, whose landing rings and
  // splashes.
  is_on_water: bool,
  is_near: bool,
  is_falling: bool,
  // Index of this fall of the streak, part of the seed of its draws.
  cycle: u32,
};

struct RainVarying {
  @builtin(position) clip: vec4<f32>,
  @location(0) uv: vec2<f32>,
  // View space position, for the light scattered towards the eye.
  @location(1) view_at: vec3<f32>,
  // Progress of a splash through its life, from 0 to 1; 0 for a streak.
  @location(2) life: f32,
  // 1 where a splash lands on water; 0 otherwise and for a streak.
  @location(3) on_water: f32,
};

// A ring's corner: its offset from the landing in metres along renderer `x` and `z`, the seconds since, the ring's
// strength, and 1 where the drop landed in water.
struct RingVarying {
  @builtin(position) clip: vec4<f32>,
  @location(0) offset: vec2<f32>,
  @location(1) since: f32,
  @location(2) strength: f32,
  @location(3) in_water: f32,
};

// Output of a refractive splash: its colour over the scene and its distortion, both blended by alpha.
struct RainLook {
  @location(0) color: vec4<f32>,
  @location(1) distortion: vec4<f32>,
};

// Hashes a word with `pcg`.
fn hash(seed: u32) -> u32 {
  let state: u32 = seed * 747796405u + 2891336453u;
  let word: u32 = ((state >> ((state >> 28u) + 4u)) ^ state) * 277803737u;

  return (word >> 22u) ^ word;
}

// Returns a random number in `[0, 1]` for a streak, one of its falls and a draw.
fn random(streak: u32, cycle: u32, draw: u32) -> f32 {
  return f32(hash(streak * 0x9e3779b1u + cycle * 0x85ebca6bu + draw)) / 4294967295.0;
}

// Returns a fall's direction around the rain's axis. The extended engine's
// `random_dir(axis, randF(-drop_angle, drop_angle) * (1.5 - velocity))` adds a random direction scaled by up to that
// angle's tangent, so most drops stray far less than the widest.
fn direction_of(streak: u32, cycle: u32) -> vec3<f32> {
  let axis: vec3<f32> = rain.axis.xyz;
  let turn: f32 = random(streak, cycle, 5u) * TAU;
  let rise: f32 = random(streak, cycle, 9u) * 2.0 - 1.0;
  let flat: f32 = sqrt(1.0 - rise * rise);
  let scatter: vec3<f32> = vec3<f32>(flat * cos(turn), rise, flat * sin(turn));
  let angle: f32 = (random(streak, cycle, 4u) * 2.0 - 1.0) * rain.axis.w;

  return normalize(axis + scatter * random(streak, cycle, 10u) * tan(angle));
}

fn fall_of(streak: u32) -> Fall {
  return fall_back(streak, 0u);
}

// Cell and index of a far refractive drop (streak `rain.near_count` and up). Cells are as wide as the near square: the
// centre's, and rings of them around it. The centre's cell holds as many drops as the near square, for the part of it
// that the camera's square leaves out. A cell of ring `k` holds `near_count / 4k²`, so about as many drops are on
// screen at every distance (`RainUniform::squared` counts them alike).
struct FarDrop {
  cell: vec2<i32>,
  index: u32,
};

fn far_drop(far: u32) -> FarDrop {
  if (far < rain.near_count) {
    return FarDrop(vec2<i32>(0), far);
  }

  var left: u32 = far - rain.near_count;

  for (var k: u32 = 1u; k <= FAR_RINGS_MOST; k++) {
    let per_cell: u32 = max(1u, u32(floor(f32(rain.near_count) / f32(4u * k * k) + 0.5)));
    let in_ring: u32 = 8u * k * per_cell;

    if (left < in_ring) {
      let along: u32 = left / per_cell;
      let side: u32 = along / (2u * k);
      let step: i32 = i32(along % (2u * k));
      let reach: i32 = i32(k);
      var cell: vec2<i32> = vec2<i32>(-reach + step, -reach);

      if (side == 1u) {
        cell = vec2<i32>(reach, -reach + step);
      } else if (side == 2u) {
        cell = vec2<i32>(reach - step, reach);
      } else if (side == 3u) {
        cell = vec2<i32>(-reach, reach - step);
      }

      return FarDrop(cell, left % per_cell);
    }

    left -= in_ring;
  }

  return FarDrop(vec2<i32>(0), 0u);
}

// Returns the lowest height of the treeless surface at a position, from the nearest texel, clamped to the map's edge.
fn surface_lowest_at(place: vec2<f32>) -> f32 {
  let size: vec2<i32> = vec2<i32>(textureDimensions(surface_lowest));
  let uv: vec2<f32> = (place - rain.surface.xy) / (rain.surface.z * 2.0) + 0.5;

  return textureLoad(surface_lowest, clamp(vec2<i32>(uv * vec2<f32>(size)), vec2<i32>(0), size - 1), 0).x;
}

// Returns a streak's fall, `back` falls before the current one, aged from its own start.
fn fall_back(streak: u32, back: u32) -> Fall {
  let eye: vec3<f32> = camera.position.xyz;
  // The extended engine's `Born` centres the square ahead of the camera's look (`aim`).
  let centre: vec2<f32> = eye.xz + rain.aim.xy;
  let is_refractive: bool = rain.is_refractive != 0u;
  // Side of the near square, and the cell of a far drop, which seeds its draws so it stays the same drop as the camera
  // moves.
  let tile: f32 = rain.near;
  let is_far: bool = is_refractive && streak >= rain.near_count;
  let far: FarDrop = far_drop(streak - min(streak, rain.near_count));
  let cell: vec2<i32> = vec2<i32>(floor(centre / tile)) + far.cell;
  let cell_key: u32 = hash(bitcast<u32>(cell.x) * 0x9e3779b1u ^ hash(bitcast<u32>(cell.y) + far.index * 0x85ebca6bu));
  let key: u32 = select(streak, cell_key, is_far);
  let speed: f32 = mix(rain.streak.z, rain.streak.w, random(key, 0u, 0u));
  let period: f32 = rain.fall.y / speed;
  let phase: f32 = rain.time / period + random(key, 0u, 1u);
  let cycle: u32 = u32(max(floor(phase) - f32(back), 0.0));
  let age: f32 = (fract(phase) + f32(back)) * period;
  let picked: vec2<f32> = vec2<f32>(random(key, cycle, 2u), random(key, cycle, 3u));
  // A near column is fixed in the world and wrapped around the square's centre; a far one is fixed in its cell.
  let wrapped: vec2<f32> = picked * tile - centre + tile / 2.0;
  let around: vec2<f32> = wrapped - floor(wrapped / tile) * tile - tile / 2.0;
  let placed: vec2<f32> = select(centre + around, (vec2<f32>(cell) + picked) * tile, is_far);
  let column: vec3<f32> = vec3<f32>(placed.x, eye.y, placed.y);
  let from_centre: vec2<f32> = abs(placed - centre);
  let out: f32 = max(from_centre.x, from_centre.y);
  let direction: vec3<f32> = direction_of(key, cycle);
  // The fall starts `source_offset` above the camera, set back along its direction so it passes through its column.
  let start: f32 = rain.fall.x / -direction.y;
  // Refractive drops land on the level's water where it is above the cover (`rain.water`, unset for the engine's
  // drops).
  let water: f32 = select(-1e9, top_down_height(surface_water, rain.water, rain.water_shape.x, rain.water_shape.y,
    column), rain.water.z > 0.0);
  let covered: f32 = top_down_height(cover, rain.window, rain.cover_shape.x, rain.cover_shape.y, column);
  let ground: f32 = max(covered, water);
  var fall: Fall;

  fall.key = key;
  fall.age = age;
  fall.direction = direction;
  fall.is_on_water = water > covered;
  fall.is_on_foliage =
    !fall.is_on_water && rain.surface.z > 0.0 && covered > surface_lowest_at(column.xz) + FOLIAGE_GAP;
  // A far drop inside the near square, which has its own drops, or past the whole square's half side is not drawn.
  fall.is_near = !is_far;
  fall.is_falling = streak < rain.count && floor(phase) >= f32(back) &&
    (!is_far || (out > tile * 0.5 && out <= rain.fall.z * 0.5));
  fall.cycle = cycle;

  // A refractive drop lands at its column at a set moment of its period, so its ring and splash do not depend on the
  // camera. The fall is laid back up its direction from there and shown from `source_offset` above the camera.
  if (is_refractive) {
    let landing: f32 = period * REFRACTIVE_LANDING;
    let is_landing: bool = ground > eye.y - rain.fall.y;

    fall.landing = select(NEVER_LANDS, landing, is_landing);
    fall.landed = vec3<f32>(column.x, select(eye.y - rain.fall.y, ground, is_landing), column.z);
    fall.head = fall.landed - direction * speed * (landing - age);
    fall.is_falling = fall.is_falling && (fall.head.y <= eye.y + rain.fall.x || age >= landing);

    return fall;
  }

  let reach: f32 = (ground - column.y) / direction.y;
  let landing: f32 = (reach + start) / speed;

  fall.landing = select(NEVER_LANDS, landing, landing < period);
  fall.head = column + direction * (speed * age - start);
  fall.landed = column + direction * reach;

  return fall;
}

// Returns whether a point on a fall's path is reached from the sky, past every cover upwind of it. The path is looked
// over as high as any drop is drawn over the lowest landing.
fn is_from_sky(fall: Fall, point: vec3<f32>, bias: f32) -> bool {
  let back: vec3<f32> = -fall.direction;

  return is_path_open(cover, cover_pyramid, rain.window, rain.cover_shape.xy, point, back,
    (rain.fall.x + rain.fall.y) / back.y, bias);
}

// Returns whether a fall reaches its landing from the sky. The ground may rise beside the landing by a slope's height
// over a texel of the cover.
fn is_landing_from_sky(fall: Fall) -> bool {
  let texel: f32 = rain.window.z * 2.0 / rain.cover_shape.x;

  return is_from_sky(fall, fall.landed, COVER_BIAS + texel * COVER_SLOPE_MOST);
}

// Emits a corner of a streak's quad, which faces the camera from tail to head and collapses onto the head when it has
// landed, is under a cover or is not drawn. Each fall picks one of the engine's two mirrored coordinate sets, and each
// refractive fall its own length and width, so the streaks do not look alike.
fn streak_vertex(vertex_index: u32, view_projection: mat4x4<f32>) -> RainVarying {
  let streak: u32 = vertex_index / 6u;
  var corners: array<vec2<f32>, 6> = CORNERS;
  let corner: vec2<f32> = corners[vertex_index % 6u];
  let fall: Fall = fall_of(streak);
  let picked: vec2<f32> = vec2<f32>(random(fall.key, fall.cycle, 11u), random(fall.key, fall.cycle, 12u));
  let size: vec2<f32> = select(vec2<f32>(1.0), mix(STREAK_LEAST, vec2<f32>(1.0), picked), rain.is_refractive != 0u);
  let tail: vec3<f32> = fall.head - fall.direction * rain.color.w * rain.streak.x * size.x;
  let middle: vec3<f32> = mix(tail, fall.head, 0.5);
  let side: vec3<f32> = cross(normalize(middle - camera.position.xyz), fall.direction);
  let placed: vec3<f32> = mix(tail, fall.head, corner.y) + side * corner.x * rain.streak.y * size.y;
  let is_shown: bool = fall.is_falling && fall.age < fall.landing && is_from_sky(fall, fall.head, COVER_BIAS);
  let shown: vec3<f32> = select(fall.head, placed, is_shown);
  let first: vec2<f32> = vec2<f32>(corner.y, (1.0 - corner.x) * 0.5);
  var out: RainVarying;

  out.clip = view_projection * vec4<f32>(shown, 1.0);
  out.uv = select(vec2<f32>(1.0) - first, first, random(fall.key, fall.cycle, 6u) < 0.5);
  out.view_at = (camera.view * vec4<f32>(shown, 1.0)).xyz;
  out.life = 0.0;
  out.on_water = 0.0;

  return out;
}

// Emits a streak drawn into the scene, through the jittered camera.
@vertex
fn vs_streak(@builtin(vertex_index) vertex_index: u32) -> RainVarying {
  return streak_vertex(vertex_index, camera.view_projection);
}

// Emits a refractive streak drawn over the temporal resolve's image, through the camera without jitter.
@vertex
fn vs_streak_over(@builtin(vertex_index) vertex_index: u32) -> RainVarying {
  return streak_vertex(vertex_index, camera.motion_current);
}

// Returns how many falls back a streak's splash belongs to: 1 while the last fall's splash can still last and this fall
// has not landed, else 0. A drop that lands late in its period falls again before its splash ends.
fn splashing_back(age: f32, landing: f32, pace: f32) -> u32 {
  return select(0u, 1u, age < landing && age < SPLASH_TIME * pace);
}

// `CEffect_Rain::Hit`: half the landing drops, or `splash_look.w` of the refractive ones, leave a randomly turned
// splash that shrinks to nothing. A refractive splash opens from `SPLASH_OPENING` to full size instead, as it fades.
@vertex
fn vs_splash(@builtin(vertex_index) vertex_index: u32) -> RainVarying {
  let streak: u32 = vertex_index / rain.splash_indices;
  let index: u32 = splash_indices[vertex_index % rain.splash_indices];
  let position: vec4<f32> = splash_vertices[index * 2u];
  let coordinate: vec4<f32> = splash_vertices[index * 2u + 1u];
  var fall: Fall = fall_of(streak);

  if (splashing_back(fall.age, fall.landing, rain.pace) != 0u) {
    fall = fall_back(streak, 1u);
  }

  let since: f32 = (fall.age - fall.landing) / rain.pace;
  let life: f32 = saturate(since / SPLASH_TIME);
  let scale: f32 = select(1.0 - life, mix(SPLASH_OPENING, 1.0, life), rain.is_refractive != 0u);
  let turn: f32 = random(fall.key, fall.cycle, 7u) * PI * 2.0;
  let c: f32 = cos(turn);
  let s: f32 = sin(turn);
  let turned: vec3<f32> = vec3<f32>(position.x * c + position.z * s, position.y, position.z * c - position.x * s);
  let splashing: f32 = select(0.5, rain.splash_look.w, rain.is_refractive != 0u);
  let is_shown: bool =
    fall.is_falling && fall.is_near && !fall.is_on_foliage && random(fall.key, fall.cycle, 8u) < splashing &&
    since >= 0.0 &&
    since < SPLASH_TIME &&
    is_landing_from_sky(fall);
  let placed: vec3<f32> = select(fall.landed, fall.landed + turned * scale, is_shown);
  var out: RainVarying;

  out.clip = camera.view_projection * vec4<f32>(placed, 1.0);
  out.uv = coordinate.xy;
  out.view_at = (camera.view * vec4<f32>(placed, 1.0)).xyz;
  out.life = life;
  out.on_water = f32(fall.is_on_water);

  return out;
}

// Returns whether a fall lands in water: on the level's water, or in a puddle's site inside its damp rim
// (`PUDDLE_BARE`), since a ring from the ground beside a puddle would cross it without a cause. Water in a relief's
// hollows is known only to the pixel that draws it, so a landing there does not count.
fn lands_in_water(fall: Fall) -> bool {
  if (fall.is_on_water) {
    return true;
  }

  return rain.surface.z > 0.0 &&
    site_reach(puddles, rain.surface, rain.water_shape.z, fall.landed, RING_SLACK) < PUDDLE_BARE;
}

// Emits the rings of each near drop's current and last fall, so a ring keeps spreading as its streak falls again. A
// ring is a quad as wide as its front on the rain's rings, a wrapping top-down tile of the level `rain.near` metres on
// a side. Four copies, moved a tile across, along and both towards the nearest edges, carry a ring over the tile's
// edge.
//
// Every landing is drawn and marked by whether it is in water (`lands_in_water`). The tile repeats past the drops'
// square, so a ring left out for the ground it fell on would be missing from distant water.
@vertex
fn vs_ring(@builtin(vertex_index) vertex_index: u32) -> RingVarying {
  let copy: u32 = (vertex_index / 6u) % 4u;
  let streak: u32 = vertex_index / RING_VERTICES;
  let back: u32 = (vertex_index / (RING_VERTICES / 2u)) % 2u;
  var corners: array<vec2<f32>, 6> = CORNERS;
  let corner: vec2<f32> = vec2<f32>(corners[vertex_index % 6u].x, corners[vertex_index % 6u].y * 2.0 - 1.0);
  let fall: Fall = fall_back(streak, back);
  let since: f32 = (fall.age - fall.landing) / rain.pace;
  let is_spreading: bool =
    fall.is_falling && fall.is_near && !fall.is_on_foliage && since >= 0.0 && since < RING_TIME &&
    is_landing_from_sky(fall);
  let offset: vec2<f32> = corner * (RING_START + RING_SPEED * since + RING_WAVE * 0.25) * rain.fall.w;
  let tile: f32 = rain.near;
  let within: vec2<f32> = fract(fall.landed.xz / tile);
  let toward: vec2<f32> = select(vec2<f32>(1.0), vec2<f32>(-1.0), within > vec2<f32>(0.5));
  let moved: vec2<f32> = toward * vec2<f32>(f32(copy & 1u), f32(copy >> 1u));
  let placed: vec2<f32> = (within + moved + offset / tile) * 2.0 - 1.0;
  var out: RingVarying;

  out.clip = select(vec4<f32>(2.0, 2.0, 0.5, 1.0), vec4<f32>(placed.x, -placed.y, 0.5, 1.0), is_spreading);
  out.offset = offset;
  out.since = since;
  out.strength = mix(0.5, 1.0, random(fall.key, fall.cycle, 13u));
  out.in_water = 0.0;

  if (is_spreading && lands_in_water(fall)) {
    out.in_water = 1.0;
  }

  return out;
}

// Writes a ring's tilt, its square, and its square again where the drop landed in water, added over the others. The
// ring is a train of waves behind its front that fades as it spreads. The last value over the one before is the share
// of the tilt made by landings in water (`read_rain_rings`).
@fragment
fn fs_ring(in: RingVarying) -> @location(0) vec4<f32> {
  let distance: f32 = length(in.offset) / rain.fall.w;
  let behind: f32 = RING_START + RING_SPEED * in.since - distance;
  let train: f32 = behind / (RING_WAVE * RING_TRAIN);

  if (train < 0.0 || train > 1.0) {
    discard;
  }

  let fade: f32 = 1.0 - in.since / RING_TIME;
  let slope: f32 = cos(TAU * behind / RING_WAVE) * sin(PI * train) * fade * fade * in.strength;
  let tilt: vec2<f32> = normalize(in.offset + vec2<f32>(1e-6, 0.0)) * slope;

  return vec4<f32>(tilt, dot(tilt, tilt), dot(tilt, tilt) * in.in_water);
}

// `effects\rain` over `stub_default`: the texture times the rain's colour, blended by alpha and unlit. It is painted
// for the engine's display, and blends in display values (`frame/display_blend`).
fn shade(texel: vec4<f32>) -> vec4<f32> {
  return vec4<f32>(picture_for_display(texel.rgb * rain.color.rgb, rain.display), texel.a * rain.color.a);
}

@fragment
fn fs_streak(in: RainVarying) -> @location(0) vec4<f32> {
  return shade(textureSample(streak_texture, rain_sampler, in.uv));
}

@fragment
fn fs_splash(in: RainVarying) -> @location(0) vec4<f32> {
  return shade(textureSample(splash_texture, rain_sampler, in.uv));
}

// The four drawn texels around a screen position from 0 to 1, and their bilinear weights. The streaks draw over the
// resolved image but read the jittered frame's depth and light, where a single texel would flip at every edge.
struct ScreenTexels {
  texels: array<vec2<i32>, 4>,
  weights: vec4<f32>,
};

fn screen_texels(at: vec2<f32>) -> ScreenTexels {
  let size: vec2<i32> = vec2<i32>(textureDimensions(depth_target));
  let position: vec2<f32> = at * vec2<f32>(size) - 0.5;
  let corner: vec2<i32> = vec2<i32>(floor(position));
  let f: vec2<f32> = position - floor(position);
  let last: vec2<i32> = size - 1;
  var out: ScreenTexels;

  out.texels = array<vec2<i32>, 4>(clamp(corner, vec2<i32>(0), last), clamp(corner + vec2<i32>(1, 0), vec2<i32>(0), last),
    clamp(corner + vec2<i32>(0, 1), vec2<i32>(0), last), clamp(corner + vec2<i32>(1, 1), vec2<i32>(0), last));
  out.weights = vec4<f32>((1.0 - f.x) * (1.0 - f.y), f.x * (1.0 - f.y), (1.0 - f.x) * f.y, f.x * f.y);

  return out;
}

// Returns the share of the frame around a position that is behind a reversed depth; the sky is behind everything.
fn share_behind(at: vec2<f32>, depth: f32) -> f32 {
  let screen: ScreenTexels = screen_texels(at);
  var share: f32 = 0.0;

  for (var index: i32 = 0; index < 4; index++) {
    share += select(0.0, screen.weights[index], textureLoad(depth_target, screen.texels[index], 0) < depth);
  }

  return share;
}

// Returns the frame's light around a position, filtered between its texels.
fn light_about(at: vec2<f32>) -> vec3<f32> {
  let screen: ScreenTexels = screen_texels(at);
  var light: vec3<f32> = vec3<f32>(0.0);

  for (var index: i32 = 0; index < 4; index++) {
    light += textureLoad(light_target, screen.texels[index], 0).rgb * screen.weights[index];
  }

  return light;
}

// Returns the opacity of a refractive drop: its map's alpha, faded out within `NEAR_FADE` of the eye.
fn drop_cover(texel: vec4<f32>, view_at: vec3<f32>) -> f32 {
  return texel.a * smoothstep(NEAR_FADE.x, NEAR_FADE.y, -view_at.z);
}

// Returns the light a drop at `view_at` scatters towards the eye: the sky's, as matter in the air takes it
// (`unfacing_light`), and the sun's through a Henyey-Greenstein phase that is 1 where it scatters evenly, greyed
// (`air_greyed`). Under the engine's light the sky's part is the weather's hemisphere, as in its forward passes.
fn scattered_light(state: Lighting, view_at: vec3<f32>) -> vec3<f32> {
  let facing: f32 = dot(normalize(view_at), state.to_sun.xyz);
  let square: f32 = SUN_ASYMMETRY * SUN_ASYMMETRY;
  let phase: f32 = (1.0 - square) / pow(1.0 + square - 2.0 * SUN_ASYMMETRY * facing, 1.5);
  let sun: vec3<f32> = air_greyed(state.sun.rgb * phase * SUN_SCATTER);

  if (is_lighting_physical(state)) {
    return unfacing_light(state, 0.0) + sun;
  }

  return air_greyed(state.forward_sky_light.rgb * 2.0 * light_scale(state)) + sun;
}

// Returns `scattered_light` as a displayed colour, at the frame's exposure like a lit surface.
fn scattered(view_at: vec3<f32>) -> vec3<f32> {
  return shown_from_light(scattered_light(lighting, view_at), frame_scale(lighting, exposure));
}

// `effects_rain.ps` at its high quality, drawn over the displayed image, `rain.aim.zw` texels in size:
// 1. The blurred image behind the drop is read, bent by its map where the bend lands on something behind the drop.
// 2. The light around it, read with a wider bend, is screened over as a fake reflection.
// 3. The result is mixed by `look.y` towards the light the drop scatters (`scattered`), where SSS adds the hemisphere.
// 4. It is blended by the map's alpha times the drops' cover, where nothing nearer hides it, as display values blend
//    over the image behind.
//
// The depth is tested here, since no depth attachment has the displayed image's size. The arithmetic is on displayed
// colours, as in the engine's forward passes, converted by `picture_from_display` and back. The light is read
// unconverted, as `s_accumulator` is.
@fragment
fn fs_streak_refractive(in: RainVarying) -> @location(0) vec4<f32> {
  let texel: vec4<f32> = textureSample(drop_map, map_sampler, in.uv);
  let at: vec2<f32> = in.clip.xy / rain.aim.zw;
  let cover: f32 = drop_cover(texel, in.view_at) * rain.look.x;

  // Much of a streak's quad is clear or behind something, and reads neither the scene's picture nor its light.
  if (cover <= 0.0) {
    discard;
  }

  let seen_share: f32 = share_behind(at, in.clip.z);

  if (seen_share <= 0.0) {
    discard;
  }

  let bend: vec2<f32> = texel.xy * 2.0 - 1.0;
  let hemisphere: vec3<f32> = lighting.forward_sky_light.rgb;
  let bright: f32 = saturate(dot(hemisphere, vec3<f32>(1.0)));
  let refraction: vec2<f32> = normalize(vec3<f32>(bend * DROP_BEND * rain.look.z, 1.0)).xy;
  let reflection: vec2<f32> = normalize(vec3<f32>(bend * (0.2 + bright * 0.5), 1.0)).xy;
  // Depth is reversed, so a surface behind the drop has a smaller value and the sky zero.
  let bent: vec2<f32> = refraction * share_behind(saturate(at + refraction), in.clip.z);
  let display: vec4<f32> = rain.display;
  let seen: vec3<f32> = picture_from_display(
    scene_shown(textureSampleLevel(refracted, refracted_sampler, saturate(at + bent), 0.0).rgb),
    display,
  );
  let light: vec3<f32> = light_about(saturate(at + reflection));
  let glint: vec3<f32> = saturate(light * rain.look.w);
  let shown: vec3<f32> =
    mix(1.0 - (1.0 - seen) * (1.0 - glint), picture_from_display(scattered(in.view_at), display), rain.look.y);

  let opacity: f32 = authored_opacity(cover, luminance(seen) / max(luminance(shown), 1e-4));

  return vec4<f32>(
    scene_from_shown(picture_for_display(saturate(shown), display)),
    opacity * seen_share,
  );
}

// `effects_rain_splash.ps`: the light the splash scatters, covered by its map's alpha times `splash_look.x` and fading
// as the square of its remaining life. Its map also bends the ground under it by `splash_look.y` through the distortion
// target, as a distorting particle's `l_special` pass does, where SSS bends a blurred copy. It blends in display
// values.
@fragment
fn fs_splash_refractive(in: RainVarying) -> RainLook {
  let texel: vec4<f32> = textureSample(splash_map, map_sampler, in.uv);
  let outward: vec2<f32> = texel.xy * 2.0 - 1.0;
  let cover: f32 = texel.a * (1.0 - in.life) * (1.0 - in.life) * mix(1.0, SPLASH_ON_WATER, in.on_water);
  var out: RainLook;

  out.color = vec4<f32>(scattered(in.view_at), cover * rain.splash_look.x);
  out.distortion = vec4<f32>(vec2<f32>(NEUTRAL_DISTORTION) + outward * rain.splash_look.y, 0.0, cover);

  return out;
}

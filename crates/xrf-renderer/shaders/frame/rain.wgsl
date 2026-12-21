#import "common/camera"
#import "common/scene_light"
#import "common/display_transform"
#import "common/hmodel"
#import "common/rain_shadow_map"

// The rain `dxRainRender` draws, over the finished scene and tested against its depth: every streak a quad and every
// splash a copy of its model, each placed by its streak's fall, which is `Born` and `RenewItem` made stateless. Each
// streak falls again and again at its own speed from a column of the level a square about the camera wraps as it moves,
// and stops where the cover under that column stands, which is where its splash is. The fall's shape is the uniform's:
// the extended engine's for both drops, the refractive ones as Screen Space Shaders' rain shapes it (`ssfx_rain_1`,
// `drops_setup`). The refractive streaks draw after the temporal resolve, over a copy of the image it shows, so no
// history carries them; where they land, each leaves a ring on the water, drawn into the rain's rings from overhead, a
// tile of the level its columns repeat over.

// The rain, its cover, the streak's and the splash's textures, and the splash's model in renderer space (its position,
// then its coordinate, a vertex); for the refractive drops, the shown image blurred small, their maps and their
// sampler, the depth, the light, the lighting and the exposure.
#import "generated/frame/rain"
#import "common/math"
#import "common/luminance"
#import "common/puddle_site"

// `particles_time`: seconds a splash lasts.
const SPLASH_TIME: f32 = 0.3;

// `effects_rain.ps`: how far a drop bends the blurred scene behind it, in screen widths, before its refraction.
const DROP_BEND: f32 = 0.0125;

// Metres from the eye over which an refractive drop fades in: one nearer would cover much of the screen as a soft
// pillar, where a real one passes too fast to be seen.
const NEAR_FADE: vec2<f32> = vec2<f32>(0.5, 2.0);

// How strongly a drop scatters the sun forwards, Henyey-Greenstein's asymmetry, and how much of the sun it scatters
// at all: water drops send most of their light on past them, so rain against the sun glows.
const SUN_ASYMMETRY: f32 = 0.5;
const SUN_SCATTER: f32 = 0.1;

// The least of its length and of its width an refractive streak is drawn at, each fall picking between it and all.
const STREAK_LEAST: vec2<f32> = vec2<f32>(0.6, 0.75);

// How large a splash stands as it lands, of its full size, which it opens to as it fades.
const SPLASH_OPENING: f32 = 0.6;

// How much of an refractive splash shows where it lands on water, whose rings show the drop's landing: a grey crown
// over dark water would draw the eye.
const SPLASH_ON_WATER: f32 = 0.35;

// A ring an refractive drop leaves where it lands, at its designed size (`rain.fall.w` scales it): seconds it spreads
// for, the metres its front starts at and spreads a second, its waves' length, and how many of them its train runs
// behind the front.
const RING_TIME: f32 = 0.7;
const RING_START: f32 = 0.01;
const RING_SPEED: f32 = 0.35;
const RING_WAVE: f32 = 0.07;
const RING_TRAIN: f32 = 2.0;

// Metres past the band a puddle's site holds water over a landing may stand and still be in its puddle: the rain's
// cover is read coarser than the sites are placed.
const RING_SLACK: f32 = 0.15;

// When a fall that ends before it reaches the cover lands: never, however many falls back it is read.
const NEVER_LANDS: f32 = 1e9;

// The most rings of far cells about the near square, past the widest square's half side.
const FAR_RINGS_MOST: u32 = 8u;

// Vertices a near drop's rings take (`vs_ring`, `RainPass::RING_VERTICES`): its fall's ring and its last fall's, each
// copied four times about the rings' tile, a copy a quad of two triangles.
const RING_VERTICES: u32 = 48u;

// How far through its period an refractive drop lands, the rest waited out before it falls again, as the extended
// engine's drops are born again as they land.
const REFRACTIVE_LANDING: f32 = 0.85;

// Metres over the level's surface without its trees a landing stands on foliage, which an refractive drop vanishes into
// without a splash or a ring: the rain shadow map holds the trees, which keep the ground under them dry, where
// the extended engine's pick of the level's collision passes through them.
const FOLIAGE_GAP: f32 = 1.0;

// What the distortion target holds where nothing distorts it, `ViewTargets::NEUTRAL_DISTORTION`.
const NEUTRAL_DISTORTION: f32 = 127.0 / 255.0;

// One streak's quad: its corners across it from minus one to one, then from its tail to its head, as two triangles.
const CORNERS: array<vec2<f32>, 6> = array<vec2<f32>, 6>(
  vec2<f32>(-1.0, 0.0), vec2<f32>(1.0, 0.0), vec2<f32>(-1.0, 1.0),
  vec2<f32>(-1.0, 1.0), vec2<f32>(1.0, 0.0), vec2<f32>(1.0, 1.0),
);

struct Fall {
  // What its draws are seeded by: its streak near, its cell and its place in it far.
  key: u32,
  // Seconds into this fall, and when it lands, `NEVER_LANDS` where it does not within its period.
  age: f32,
  landing: f32,
  direction: vec3<f32>,
  head: vec3<f32>,
  landed: vec3<f32>,
  // Whether it lands on foliage, over the level's surface without its trees, which neither splashes nor rings.
  is_on_foliage: bool,
  // Whether it lands on the level's water rather than the cover, and whether it is a near drop, of the square every
  // refractive drop falls in, whose landings ring the water and splash.
  is_on_water: bool,
  is_near: bool,
  is_falling: bool,
  // Which fall of the streak, which every further draw is seeded by.
  cycle: u32,
};

struct RainVarying {
  @builtin(position) clip: vec4<f32>,
  @location(0) uv: vec2<f32>,
  // Where the point stands in view space, which the light it scatters towards the eye is measured by.
  @location(1) view_at: vec3<f32>,
  // How far through its life a splash is, from nought to one; nought for a streak.
  @location(2) life: f32,
  // One where a splash lands on water, nought otherwise and for a streak.
  @location(3) on_water: f32,
};

// A ring on the rain's rings: where it stands from its drop's landing, metres in renderer `x` and `z`, seconds since,
// how strongly it rises, and one where its drop landed in water.
struct RingVarying {
  @builtin(position) clip: vec4<f32>,
  @location(0) offset: vec2<f32>,
  @location(1) since: f32,
  @location(2) strength: f32,
  @location(3) in_water: f32,
};

// What the refractive drops draw before the resolve: its colour over the scene, and the distortion under it, by their
// alpha.
struct RainLook {
  @location(0) color: vec4<f32>,
  @location(1) distortion: vec4<f32>,
};

// `pcg`: a word hashed into another, every bit of it depending on every bit given.
fn hash(seed: u32) -> u32 {
  let state: u32 = seed * 747796405u + 2891336453u;
  let word: u32 = ((state >> ((state >> 28u) + 4u)) ^ state) * 277803737u;

  return (word >> 22u) ^ word;
}

// A number in `[0, 1]` for a streak, a fall of it and a draw.
fn random(streak: u32, cycle: u32, draw: u32) -> f32 {
  return f32(hash(streak * 0x9e3779b1u + cycle * 0x85ebca6bu + draw)) / 4294967295.0;
}

// The way a fall goes, about the rain's way: the extended engine's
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

// Where a far refractive drop falls (`rain.near_count` and on): the cell of the level it falls in, a cell a near square
// wide, the one under the near square's centre and rings of them about it, and which of the cell's drops it is. The
// centre's cell holds as many as the near square, for what of it the near square, following the camera, leaves out;
// a ring `k` cells out `near_count / 4k²` a cell, so the drops on screen stay about as many at every distance, as a
// drop far off is drawn small (`RainUniform::squared` counts them alike).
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

// The level surface's lowest height at a place, the ground without its trees, the nearest texel's; the map's edge's
// past it.
fn surface_lowest_at(place: vec2<f32>) -> f32 {
  let size: vec2<i32> = vec2<i32>(textureDimensions(surface_lowest));
  let uv: vec2<f32> = (place - rain.surface.xy) / (rain.surface.z * 2.0) + 0.5;

  return textureLoad(surface_lowest, clamp(vec2<i32>(uv * vec2<f32>(size)), vec2<i32>(0), size - 1), 0).x;
}

// A streak's fall `back` falls before this one, aged from its own start; never falling before the rain's first.
fn fall_back(streak: u32, back: u32) -> Fall {
  let eye: vec3<f32> = camera.position.xyz;
  // The extended engine's `Born` aims ahead of where the camera looks (`aim`).
  let centre: vec2<f32> = eye.xz + rain.aim.xy;
  let is_refractive: bool = rain.is_refractive != 0u;
  // The near square's side, every drop in it falling, and the cell a far drop falls in, its draws seeded by the cell
  // and its place in it, so it stays the same drop where it falls however the camera moves.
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
  // A near column of the level, kept where it is as the camera moves and wrapped around the square's centre; a far
  // one in its cell.
  let wrapped: vec2<f32> = picked * tile - centre + tile / 2.0;
  let around: vec2<f32> = wrapped - floor(wrapped / tile) * tile - tile / 2.0;
  let placed: vec2<f32> = select(centre + around, (vec2<f32>(cell) + picked) * tile, is_far);
  let column: vec3<f32> = vec3<f32>(placed.x, eye.y, placed.y);
  let from_centre: vec2<f32> = abs(placed - centre);
  let out: f32 = max(from_centre.x, from_centre.y);
  let direction: vec3<f32> = direction_of(key, cycle);
  // It starts `source_offset` over the camera, set back along its way so it falls through its column.
  let start: f32 = rain.fall.x / -direction.y;
  // The refractive drops land on the level's water where it stands over the cover (`rain.water`, none for the
  // engine's).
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
  // A far drop falling in the near square, whose own drops fall there, or past the square's half side, is not drawn.
  fall.is_near = !is_far;
  fall.is_falling = streak < rain.count && floor(phase) >= f32(back) &&
    (!is_far || (out > tile * 0.5 && out <= rain.fall.z * 0.5));
  fall.cycle = cycle;

  // The refractive drop lands at its column at a set moment of its period, so where and when it lands, which its ring
  // and splash show, holds still however the camera moves; its fall is laid back up its way from there, shown from
  // `source_offset` over the camera.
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

// A streak's quad facing the camera from its tail to its head through `view_projection`, collapsed onto its head while
// it has landed or is not drawn; its coordinate one of the engine's two sets, one mirroring the other, picked each
// fall; each refractive fall its own length and width, so the streaks do not read as one set of lines.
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
  let shown: vec3<f32> = select(fall.head, placed, fall.is_falling && fall.age < fall.landing);
  let first: vec2<f32> = vec2<f32>(corner.y, (1.0 - corner.x) * 0.5);
  var out: RainVarying;

  out.clip = view_projection * vec4<f32>(shown, 1.0);
  out.uv = select(vec2<f32>(1.0) - first, first, random(fall.key, fall.cycle, 6u) < 0.5);
  out.view_at = (camera.view * vec4<f32>(shown, 1.0)).xyz;
  out.life = 0.0;
  out.on_water = 0.0;

  return out;
}

// The streaks drawn into the scene, through the frame's jittered camera.
@vertex
fn vs_streak(@builtin(vertex_index) vertex_index: u32) -> RainVarying {
  return streak_vertex(vertex_index, camera.view_projection);
}

// The refractive streaks drawn over the image the temporal resolve shows, through the camera without its jitter.
@vertex
fn vs_streak_over(@builtin(vertex_index) vertex_index: u32) -> RainVarying {
  return streak_vertex(vertex_index, camera.motion_current);
}

// How many falls back the splash a streak may show is, by its fall's age and landing and the rain's pace: none once it
// landed, else one while the last fall's splash could last, as a drop landing late in its period falls again before its
// splash ends.
fn splashing_back(age: f32, landing: f32, pace: f32) -> u32 {
  return select(0u, 1u, age < landing && age < SPLASH_TIME * pace);
}

// `CEffect_Rain::Hit`: half the drops that land leave a splash (the refractive, `splash_look.w` of them), turned at
// random and shrinking to nothing; the refractive splash opens from `SPLASH_OPENING` of its size to all of it instead,
// as it fades.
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
    since < SPLASH_TIME;
  let placed: vec3<f32> = select(fall.landed, fall.landed + turned * scale, is_shown);
  var out: RainVarying;

  out.clip = camera.view_projection * vec4<f32>(placed, 1.0);
  out.uv = coordinate.xy;
  out.view_at = (camera.view * vec4<f32>(placed, 1.0)).xyz;
  out.life = life;
  out.on_water = f32(fall.is_on_water);

  return out;
}

// Whether a fall lands in water, which alone rings where the drops are seen landing: on the level's water, or within a
// puddle's site short of its soft rim, where the ground is only damp (`PUDDLE_BARE`, as far in as no grass stands). A
// ring from the ground beside a puddle would cross it with nothing in the water to have made it. The water filling a
// relief's hollows is known only where a pixel draws it, so its landings count as none here.
fn lands_in_water(fall: Fall) -> bool {
  if (fall.is_on_water) {
    return true;
  }

  return rain.surface.z > 0.0 &&
    site_reach(puddles, rain.surface, rain.water_shape.z, fall.landed, RING_SLACK) < PUDDLE_BARE;
}

// Each near drop's ring where it lands, its fall's and its last fall's, so a ring spreads on as its streak falls again:
// a quad as wide as its front has spread on the rain's rings, the level's tile `rain.near` metres a side seen from
// overhead, wrapping. Four copies of each, moved a tile across, along and both towards its nearest edges, so a ring
// crossing one goes on at the other; the copies a ring does not reach clip away. Collapsed while it does not spread.
// Every landing is drawn, marked by whether it is in water (`lands_in_water`): the tile repeats past the drops' square,
// where a ring stands for rain no drop is seen making, and one left out for the ground it fell on by the camera would
// be missing from the water it repeats over far off.
@vertex
fn vs_ring(@builtin(vertex_index) vertex_index: u32) -> RingVarying {
  let copy: u32 = (vertex_index / 6u) % 4u;
  let streak: u32 = vertex_index / RING_VERTICES;
  let back: u32 = (vertex_index / (RING_VERTICES / 2u)) % 2u;
  var corners: array<vec2<f32>, 6> = CORNERS;
  let corner: vec2<f32> = vec2<f32>(corners[vertex_index % 6u].x, corners[vertex_index % 6u].y * 2.0 - 1.0);
  let fall: Fall = fall_back(streak, back);
  let since: f32 = (fall.age - fall.landing) / rain.pace;
  let is_spreading: bool = fall.is_falling && fall.is_near && !fall.is_on_foliage && since >= 0.0 && since < RING_TIME;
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

// A ring's tilt, its square, and its square again where its drop landed in water, added over the others: a train of
// waves behind its front, rising and falling over it, fading as it spreads. The last over the one before is the share
// of the tilt there that landings in water made (`read_rain_rings`).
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

// `effects\rain` over `stub_default`: the texture times the rain's colour, by its alpha, unlit and past the tonemap, a
// picture painted for the engine's display entering the scene through the frame's.
fn shade(texel: vec4<f32>) -> vec4<f32> {
  let shown: vec3<f32> = picture_for_display(texel.rgb * rain.color.rgb, rain.display);

  return vec4<f32>(scene_from_shown(shown), texel.a * rain.color.a);
}

@fragment
fn fs_streak(in: RainVarying) -> @location(0) vec4<f32> {
  return shade(textureSample(streak_texture, rain_sampler, in.uv));
}

@fragment
fn fs_splash(in: RainVarying) -> @location(0) vec4<f32> {
  return shade(textureSample(splash_texture, rain_sampler, in.uv));
}

// The four drawn texels about a place on the screen, from nought to one, and the bilinear weight of each: the streaks
// draw over the resolved image, while the depth and the light they read are the frame's as drawn, jittered; one texel
// would flip at every edge as the jitter turns, the four's weights slide with it.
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

// How much of what the frame drew about a place stands behind a point at a reversed depth (the sky behind everything).
fn share_behind(at: vec2<f32>, depth: f32) -> f32 {
  let screen: ScreenTexels = screen_texels(at);
  var share: f32 = 0.0;

  for (var index: i32 = 0; index < 4; index++) {
    share += select(0.0, screen.weights[index], textureLoad(depth_target, screen.texels[index], 0) < depth);
  }

  return share;
}

// The light the frame drew about a place, filtered between its texels.
fn light_about(at: vec2<f32>) -> vec3<f32> {
  let screen: ScreenTexels = screen_texels(at);
  var light: vec3<f32> = vec3<f32>(0.0);

  for (var index: i32 = 0; index < 4; index++) {
    light += textureLoad(light_target, screen.texels[index], 0).rgb * screen.weights[index];
  }

  return light;
}

// How much of an refractive drop shows: its map's alpha, faded out within `NEAR_FADE` of the eye.
fn drop_cover(texel: vec4<f32>, view_at: vec3<f32>) -> f32 {
  return texel.a * smoothstep(NEAR_FADE.x, NEAR_FADE.y, -view_at.z);
}

// The light a drop scatters towards the eye, as it stands at `view_at`: the sky's as on a white surface, and the sun's
// through a forward-scattering phase (Henyey-Greenstein, one where it scatters evenly), greyed (`air_greyed`). The
// sky's is what matter in the air takes (`unfacing_light`), so a night's rain is as dark as its land; under the
// engine's light the weather's hemisphere, as its forward passes take it.
fn scattered_light(state: Lighting, view_at: vec3<f32>) -> vec3<f32> {
  let facing: f32 = dot(normalize(view_at), state.to_sun.xyz);
  let square: f32 = SUN_ASYMMETRY * SUN_ASYMMETRY;
  let phase: f32 = (1.0 - square) / pow(1.0 + square - 2.0 * SUN_ASYMMETRY * facing, 1.5);
  let sun: vec3<f32> = air_greyed(state.sun.rgb * phase * SUN_SCATTER);

  if (is_lighting_physical(state)) {
    return unfacing_light(state, 0.0) + sun;
  }

  return air_greyed(state.forward_hemi.rgb * 2.0 * light_scale(state)) + sun;
}

// The light a drop scatters (`scattered_light`) as the colour it is shown as, at the frame's exposure as a lit surface
// is.
fn scattered(view_at: vec3<f32>) -> vec3<f32> {
  return shown_from_light(scattered_light(lighting, view_at), frame_scale(lighting, exposure));
}

// `effects_rain.ps` at its high quality, drawn over the shown image `rain.aim.zw` texels across and lit as modern
// engines light rain: the blurred image behind the drop, bent by its map's offset where what the bend lands on stands
// behind the drop or is sky, and screened with the light about it, read far off by a wider bend, as a fake reflection;
// then towards the light the drop scatters (`scattered`) by `look.y`, in place of SSS's hemisphere added; covered by
// the map's alpha times the drops' cover where nothing nearer stands in front of it, tested against the drawn depth
// here, with no depth attachment of the shown image's size. Its arithmetic is on the colour shown, as the engine's
// forward passes draw, the light read as it is, as `s_accumulator` is read: the image behind and the light scattered
// taken to the pictures the frame's display shows them as (`picture_from_display`), the drop entering through it.
@fragment
fn fs_streak_refractive(in: RainVarying) -> @location(0) vec4<f32> {
  let texel: vec4<f32> = textureSample(drop_map, map_sampler, in.uv);
  let bend: vec2<f32> = texel.xy * 2.0 - 1.0;
  let at: vec2<f32> = in.clip.xy / rain.aim.zw;
  let hemisphere: vec3<f32> = lighting.forward_hemi.rgb;
  let bright: f32 = saturate(dot(hemisphere, vec3<f32>(1.0)));
  let refraction: vec2<f32> = normalize(vec3<f32>(bend * DROP_BEND * rain.look.z, 1.0)).xy;
  let reflection: vec2<f32> = normalize(vec3<f32>(bend * (0.2 + bright * 0.5), 1.0)).xy;
  // The depth is reversed, so what stands behind the drop holds less of it, and the sky none. The bend goes as far as
  // what it lands on stands behind the drop, and the drop shows as far as nothing nearer stands in front of it.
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

  let cover: f32 = drop_cover(texel, in.view_at) * rain.look.x * share_behind(at, in.clip.z);

  return vec4<f32>(scene_from_shown(picture_for_display(saturate(shown), display)), cover);
}

// `effects_rain_splash.ps` as a slight addition: the light the splash scatters, covered by its map's alpha times
// `splash_look.x` and fading as the square of what is left of its life; and the ground under it bent by its map through
// the distortion target, `splash_look.y` of its units, as a distorting particle's `l_special` pass writes it, so the
// ground bends at the frame's own size where SSS bent a blurred copy of it.
@fragment
fn fs_splash_refractive(in: RainVarying) -> RainLook {
  let texel: vec4<f32> = textureSample(splash_map, map_sampler, in.uv);
  let outward: vec2<f32> = texel.xy * 2.0 - 1.0;
  let cover: f32 = texel.a * (1.0 - in.life) * (1.0 - in.life) * mix(1.0, SPLASH_ON_WATER, in.on_water);
  var out: RainLook;

  out.color = vec4<f32>(scene_from_shown(scattered(in.view_at)), cover * rain.splash_look.x);
  out.distortion = vec4<f32>(vec2<f32>(NEUTRAL_DISTORTION) + outward * rain.splash_look.y, 0.0, cover);

  return out;
}

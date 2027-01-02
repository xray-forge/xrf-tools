#import "common/ground_plane"
#import "common/math"

// Flow-field foliage motion in a wind that gusts over the level. A tree's trunk swings downwind by its height squared,
// and its branches and waving tufts are carried by a flow field drifting with the wind.
//
// Places and directions across the ground are on the ground plane, and the movements returned are in world space. The
// setup is passed in, so the trees' and the grass's programs read it from their own uniforms.

// Cells per unit of the flow field's coordinates, and of its gust layer, which is stretched along `x`.
const FLOW_CELLS: f32 = 12.0;
const GUST_CELLS: vec2<f32> = vec2<f32>(4.0, 10.0);
// Finer octave of the gust layer: its cells for each broad one at a place, and for each it drifts by. The drift's
// factor is whole, so the octave also returns to the lattice's repeat.
const GUST_OCTAVE: f32 = 2.03;
const GUST_OCTAVE_DRIFT: f32 = 2.0;
// Cells the flow field's noise repeats over, powers of two, as a mask. Every layer drifts a whole number of them over
// `FoliageWind::FLOW_REPEAT` units, so the drift can wrap there.
const FLOW_MASK: vec2<u32> = vec2<u32>(511u, 255u);
// Flow field units per metre for the branches, broad and in detail, and for the grass.
//
// Both reads of the branches drift by `FoliageWind::TREES_FLOW`, although the detail's scale is five times the broad
// one's. The grass drifts by `FoliageWind::GRASS_FLOW`.
const TREES_FLOW: f32 = 0.02;
const TREES_DETAIL_FLOW: f32 = 0.1;
const GRASS_FLOW: f32 = 0.018;

// Cell sizes of the gusts' two layers, as shares of the gusts' spacing: along the wind, which `FoliageWind::GUST_PACE`
// moves them by, and across it.
const GUST_BROAD: vec2<f32> = vec2<f32>(1.0, 2.5);
const GUST_MIDDLE: vec2<f32> = vec2<f32>(0.45, 0.9);
// Cells the gusts' noise repeats over along the wind, a power of two, as a mask (`FoliageWind::GUST_REPEAT`), so their
// movement can wrap. Across the wind it never repeats.
const GUST_MASK: vec2<u32> = vec2<u32>(1023u, 0xffffffffu);
// Factor on the wind's speed between two gusts, and in one.
const GUST_CALM: f32 = 0.3;
const GUST_DRIVEN: f32 = 1.5;
// Largest tilt of a tuft in a gust, in radians.
const GUST_TILT: f32 = 1.1;

// Wind inputs of a tree's or a tuft's motion.
//
// - `wind`: direction across the ground in `xy`, speed in `z`, the speed's root in `w`.
// - `grass`: turbulence, push and wave in `yzw`.
// - `trees`: the trunks' swing speed and bend in `yz`.
// - `anim`: drift of the flow field in `xy`, in its units within its repeat, and the trunks' clock in `z`.
// - `gusts`: strength, spacing in metres, and the cells the broad and the smaller layer have moved downwind.
struct FoliageSetup {
  wind: vec4<f32>,
  grass: vec4<f32>,
  trees: vec4<f32>,
  anim: vec4<f32>,
  gusts: vec4<f32>,
};

// Returns a unit gradient for a cell, its angle from an integer hash (xxHash32's avalanche). `cell_mask` holds the
// cells along each axis the noise repeats over.
//
// A vertex's current and previous positions are computed separately and must agree to the bit where the fields have not
// moved. The usual `fract(sin(x) × 43758.5)` hash does not guarantee that: a last-place difference in a large `sin`
// turns the gradient anywhere, which writes false motion.
fn foliage_gradient(cell: vec2<f32>, cell_mask: vec2<u32>) -> vec2<f32> {
  let key: vec2<u32> = bitcast<vec2<u32>>(vec2<i32>(cell)) & cell_mask;
  var hash: u32 = key.x * 1664525u + key.y * 1013904223u + 374761393u;

  hash = (hash ^ (hash >> 16u)) * 2246822519u;
  hash = (hash ^ (hash >> 13u)) * 3266489917u;
  hash = hash ^ (hash >> 16u);

  let angle: f32 = f32(hash >> 8u) / 16777216.0 * TAU;

  return vec2<f32>(cos(angle), sin(angle));
}

// Returns gradient noise at a point in `x` and its slope in `yz`, repeating over the cells of `cell_mask`. The fade is
// quintic, so the slope is smooth across cells.
fn foliage_noise_within(at: vec2<f32>, cell_mask: vec2<u32>) -> vec3<f32> {
  let cell: vec2<f32> = floor(at);
  let f: vec2<f32> = at - cell;
  let u: vec2<f32> = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  let du: vec2<f32> = 30.0 * f * f * (f * (f - 2.0) + 1.0);
  let ga: vec2<f32> = foliage_gradient(cell, cell_mask);
  let gb: vec2<f32> = foliage_gradient(cell + vec2<f32>(1.0, 0.0), cell_mask);
  let gc: vec2<f32> = foliage_gradient(cell + vec2<f32>(0.0, 1.0), cell_mask);
  let gd: vec2<f32> = foliage_gradient(cell + vec2<f32>(1.0, 1.0), cell_mask);
  let va: f32 = dot(ga, f);
  let vb: f32 = dot(gb, f - vec2<f32>(1.0, 0.0));
  let vc: f32 = dot(gc, f - vec2<f32>(0.0, 1.0));
  let vd: f32 = dot(gd, f - vec2<f32>(1.0, 1.0));
  let k: f32 = va - vb - vc + vd;
  let value: f32 = va + u.x * (vb - va) + u.y * (vc - va) + u.x * u.y * k;
  let slope: vec2<f32> = ga + u.x * (gb - ga) + u.y * (gc - ga) + u.x * u.y * (ga - gb - gc + gd) +
    du * (u.yx * k + vec2<f32>(vb, vc) - va);

  return vec3<f32>(value, slope);
}

// Returns the flow field at a place after `drift`, both in its units, each channel from 0 to 1 around a half. `xy` is
// the toss across the ground, from the slopes of rolling bumps; `z` is the gusts, a broad noise stretched along `x`.
fn foliage_flow(place: vec2<f32>, drift: vec2<f32>) -> vec3<f32> {
  let bumps: vec3<f32> = foliage_noise_within((place - drift) * FLOW_CELLS, FLOW_MASK);
  let broad: f32 = foliage_noise_within((place - drift) * GUST_CELLS, FLOW_MASK).x;
  let fine_at: vec2<f32> = (place * GUST_OCTAVE - drift * GUST_OCTAVE_DRIFT) * GUST_CELLS + 17.0;
  let gust: f32 = broad + 0.5 * foliage_noise_within(fine_at, FLOW_MASK).x;

  return vec3<f32>(saturate(bumps.yz * 0.25 + 0.5), saturate(gust * 0.7 + 0.5));
}

// Returns a trunk's swing at a height over its foot: across the ground plane in `xy`, and its gust from 0 to 1 in `z`.
// The phase starts at the foot's height, so neighbours swing apart.
fn foliage_trunk(foot: f32, height: f32, setup: FoliageSetup) -> vec3<f32> {
  let phase: f32 = foot + setup.anim.z * setup.trees.y;
  let swing: f32 = (cos(phase) * sin(phase * 5.0) + 0.5) * setup.trees.z;
  let speed: f32 = saturate(setup.wind.w * 1.5);
  let bend: f32 = speed * 0.006 * saturate(1.0 - height * 0.005) * height * height * swing * speed;

  return vec3<f32>(bend * setup.wind.xy, saturate((swing + 1.0) * 0.5));
}

// Returns the movement of a branch or a leaf at a place on the ground, from its height over the tree's foot and its
// texture's `v`. The flow field tosses it and its gusts push it downwind, less the further down the texture, on top of
// the trunk's swing.
fn foliage_branches(at: vec2<f32>, foot: f32, height: f32, v: f32, setup: FoliageSetup) -> vec3<f32> {
  let flow: vec3<f32> = foliage_flow(at * TREES_FLOW, setup.anim.xy);
  let detail: vec3<f32> = foliage_flow(at * TREES_DETAIL_FLOW, setup.anim.xy);
  var motion: vec3<f32> = vec3<f32>(flow.x, detail.y, flow.y) * 2.0 - 1.0;
  let trunk: vec3<f32> = foliage_trunk(foot, height, setup);

  motion = vec3<f32>(motion.xz * trunk.z * clamp(height * 0.1, 1.0, 2.5) + detail.z * setup.wind.xy, motion.y).xzy;
  motion.y *= saturate(height * 0.1);
  motion *= (1.0 - v) * setup.wind.z;

  return from_ground_plane(motion.xz + trunk.xy, motion.y);
}

// Returns the strength of the gust at a place, from 0 between two gusts to 1 in one. The noise is stretched across the
// wind, so its crests travel downwind, with the smaller layer riding the larger.
fn foliage_gust(at: vec2<f32>, setup: FoliageSetup) -> f32 {
  let wind: vec2<f32> = setup.wind.xy;
  let place: vec2<f32> = vec2<f32>(dot(at, wind), dot(at, vec2<f32>(-wind.y, wind.x)));
  let broad_at: vec2<f32> = gust_coordinate(place, setup.gusts.y * GUST_BROAD, setup.gusts.z);
  let broad: f32 = foliage_noise_within(broad_at, GUST_MASK).x;
  let middle_at: vec2<f32> = gust_coordinate(place, setup.gusts.y * GUST_MIDDLE, setup.gusts.w);
  let middle: f32 = foliage_noise_within(middle_at + vec2<f32>(17.0, broad), GUST_MASK).x;

  return smoothstep(-0.05, 0.4, broad * 0.9 + middle * 0.45);
}

// Returns the noise coordinate of a gust layer for a place along and across the wind, with a cell of `cell` metres and
// moved `moved` cells downwind.
fn gust_coordinate(place: vec2<f32>, cell: vec2<f32>, moved: f32) -> vec2<f32> {
  return place / cell - vec2<f32>(moved, 0.0);
}

// Returns the setup with its wind calmed or strengthened by the gust `risen` at a place, by the gusts' strength.
fn foliage_gusted(setup: FoliageSetup, risen: f32) -> FoliageSetup {
  let speed: f32 = setup.wind.z * mix(1.0, mix(GUST_CALM, GUST_DRIVEN, risen), saturate(setup.gusts.x));
  var gusted: FoliageSetup = setup;

  gusted.wind = vec4<f32>(setup.wind.xy, speed, saturate(sqrt(speed * 1.66)));

  return gusted;
}

// Returns the movement of a waving tuft's vertex at a place on the ground and a height over the tuft's foot: tossed by
// the flow field, then tilted downwind by the gust there.
fn foliage_grass(at: vec2<f32>, height: f32, setup: FoliageSetup) -> vec3<f32> {
  if (setup.gusts.x <= 0.0) {
    return foliage_tossed(at, height, setup);
  }

  let risen: f32 = foliage_gust(at, setup);
  let gusted: FoliageSetup = foliage_gusted(setup, risen);
  // Squared, so a gust stands out from the calm between two.
  let tilt: f32 = min(risen * risen * gusted.wind.z * setup.gusts.x, GUST_TILT);
  let lean: vec2<f32> = setup.wind.xy * sin(tilt) * height;

  return foliage_tossed(at, height, gusted) + from_ground_plane(lean, (cos(tilt) - 1.0) * height);
}

// Returns the movement of a tuft's vertex by the flow field, whose gusts push it downwind and lift it. The shortest and
// the tallest vertices are held stiffer.
fn foliage_tossed(at: vec2<f32>, height: f32, setup: FoliageSetup) -> vec3<f32> {
  let limit: f32 = saturate(height * height - 0.01) * saturate(1.0 - height * 0.1);
  let flow: vec3<f32> = foliage_flow(at * GRASS_FLOW, setup.anim.xy);
  let toss: vec2<f32> = (flow.xy * 2.0 - 1.0) * setup.grass.y;
  let push: vec2<f32> = flow.z * setup.wind.xy * setup.grass.z;

  return from_ground_plane(toss + push, flow.z * setup.grass.w) * setup.wind.z * limit;
}

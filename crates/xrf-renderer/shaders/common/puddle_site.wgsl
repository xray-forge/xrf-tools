#import "common/noise"

// Puddle sites, shared by placing the puddles and drawing them. Each world cell of the level surface holds at most one,
// its keep, shape and jitter drawn from hashes of the cell.

// Largest height difference across a site that still holds water: metres, then a share of its radius, a slope of about
// four degrees.
const SITE_LEVEL: vec2<f32> = vec2<f32>(0.15, 0.07);
// Largest stretch of a puddle, its length over its width. The site's hash sets the stretch and the turn.
const PUDDLE_STRETCH: f32 = 1.6;
// Share of a puddle's radius within which tufts shrink, short of its soft damp rim, and the share further in over which
// they shrink to nothing.
const PUDDLE_BARE: f32 = 0.85;
const PUDDLE_SHORE: f32 = 0.15;
// Share of the puddles' distance over which they fade out.
const PUDDLE_FADE: f32 = 0.15;

// Returns the share of a puddle drawn at `from_eye` metres from the eye, for puddles drawn to `distance`.
fn puddle_drawn(from_eye: f32, distance: f32) -> f32 {
  return smoothstep(distance, distance * (1.0 - PUDDLE_FADE), from_eye);
}

// Returns the share of its size a tuft keeps by one puddle. `across` is the distance of its foot from the site as a
// share of the puddle's radius, and `drawn` is from `puddle_drawn`, so no tuft is missing where no water shows.
fn puddle_tuft(across: f32, drawn: f32) -> f32 {
  return 1.0 - drawn * smoothstep(PUDDLE_BARE, PUDDLE_BARE - PUDDLE_SHORE, across);
}

// Returns three hashes of a world cell, from 0 to 1: `x` ranks the site's keep, `y` turns its puddle and `z` stretches
// it.
fn site_hash(cell: vec2<f32>) -> vec3<f32> {
  var mixed: vec3<f32> = fract(vec3<f32>(cell.xyx) * vec3<f32>(0.1031, 0.1030, 0.0973));

  mixed += dot(mixed, mixed.yxz + 33.33);

  return fract((mixed.xxy + mixed.yzz) * mixed.zyx);
}

// Returns a site's position in its world cell, from 0 to 1 each way. It has its own hash, so it does not follow the
// site's keep or shape.
fn site_jitter(cell: vec2<f32>) -> vec2<f32> {
  return hash22(cell);
}

// Returns the world cell of the first cell of a map whose corner is at `corner`. Hashes, positions and lookups all use
// world cells, so a site keeps its place as the map moves, even by a fraction of a cell.
fn site_origin(corner: vec2<f32>, cell: f32) -> vec2<f32> {
  return floor(corner / cell + 0.5);
}

// Reach of a point with no puddle about it, past any radius.
const SITE_NONE: f32 = 1e9;

// Returns the distance of the point `world`, in renderer space, from the nearest puddle's site as a share of that
// puddle's radius, or `SITE_NONE`.
//
// It searches the point's cell and those about it for puddles whose site is level with the point, within the height a
// site holds water over plus `slack` metres. Each has the turned, stretched shape the wetting draws (`site_puddle` in
// `frame/wet_patch.wgsl`), without its border's noise. `sites` holds a site per cell of `cell` metres, over the level
// surface's window `surface`.
fn site_reach(sites: texture_2d<f32>, surface: vec4<f32>, cell: f32, world: vec3<f32>, slack: f32) -> f32 {
  let cells: f32 = floor(surface.z * 2.0 / cell);
  let origin: vec2<f32> = site_origin(surface.xy - surface.z, cell);
  let at: vec2<f32> = floor(world.xz / cell) - origin;
  var reach: f32 = SITE_NONE;

  for (var y: i32 = -1; y <= 1; y++) {
    for (var x: i32 = -1; x <= 1; x++) {
      let near: vec2<f32> = at + vec2<f32>(f32(x), f32(y));

      if (any(near < vec2<f32>(0.0)) || any(near >= vec2<f32>(cells))) {
        continue;
      }

      let site: vec4<f32> = textureLoad(sites, vec2<i32>(near), 0);

      if (site.w <= 0.0 || length(world.xz - site.xy) > site.w * 2.0) {
        continue;
      }

      let hash: vec3<f32> = site_hash(origin + near);
      let turn: f32 = hash.y * 6.2831853;
      let across: vec2<f32> = vec2<f32>(cos(turn), sin(turn));
      let offset: vec2<f32> = world.xz - site.xy;
      let stretched: vec2<f32> = vec2<f32>(dot(offset, across), dot(offset, vec2<f32>(-across.y, across.x))) /
        vec2<f32>(1.0, mix(1.0, 1.0 / PUDDLE_STRETCH, hash.z));

      if (abs(world.y - site.z) < SITE_LEVEL.x + SITE_LEVEL.y * site.w + slack) {
        reach = min(reach, length(stretched) / site.w);
      }
    }
  }

  return reach;
}

// Places puddles on the level's surface seen from overhead. Each time the surface is drawn, it takes the lowest
// heights, so a railing or post over a deck is not taken for the deck, then finds one site per cell of the world: a
// spot and the largest level disc around it with no water near. Each frame, it decides by the rain which sites hold a
// puddle and how large. Heights are metres in renderer space.

#import "common/rain_shadow_map"
#import "common/puddle_site"
#import "generated/frame/puddle_sites"

// Texels on each side over which the lowest height is taken: 1.5 m in all at 0.5 m per texel.
const LOWEST_REACH: i32 = 1;
// Radii tried for a site in metres, largest first, and the factor on each within which the ground must be level. A site
// starts at a radius picked by its hash, so puddles come in every size.
const SITE_RADII: vec4<f32> = vec4<f32>(3.5, 2.5, 1.8, 1.2);
const SITE_MARGIN: f32 = 1.25;
// Metres past a site's edge that must be free of water, and the metres below the site at which water no longer counts.
const SITE_SHORE: vec2<f32> = vec2<f32>(3.0, 1.0);
// Metres past a site's edge that must be clear of dry spots.
const DRY_SPOT_CLEARANCE: f32 = 2.5;
// Vectors of dry spots in `PuddleSites`, two each, as `PuddleSitesUniform::DRY_SPOT_PAIRS`.
const DRY_SPOT_PAIRS: u32 = 32u;
const GOLDEN_ANGLE: f32 = 2.39996323;
const NOTHING: f32 = -1e8;

// Returns the height at a texel of the top-down depth, below `NOTHING` where nothing is drawn.
fn height_at(texel: vec2<i32>) -> f32 {
  let last: vec2<i32> = vec2<i32>(textureDimensions(surface)) - 1;
  let depth: f32 = textureLoad(surface, clamp(texel, vec2<i32>(0), last), 0);

  return select(shape.window.w - (1.0 - depth) * shape.shape.y, NOTHING * 2.0, depth <= 0.0);
}

@compute @workgroup_size(8, 8)
fn cs_surface_lowest(@builtin(global_invocation_id) id: vec3<u32>) {
  let size: vec2<u32> = textureDimensions(lowest);

  if (any(id.xy >= size)) {
    return;
  }

  var least: f32 = 1e9;

  for (var y: i32 = -LOWEST_REACH; y <= LOWEST_REACH; y++) {
    for (var x: i32 = -LOWEST_REACH; x <= LOWEST_REACH; x++) {
      least = min(least, height_at(vec2<i32>(id.xy) + vec2<i32>(x, y)));
    }
  }

  textureStore(lowest, id.xy, vec4<f32>(least, 0.0, 0.0, 0.0));
}

// Returns the lowest height at a world position, below `NOTHING` outside the map.
fn lowest_at(place: vec2<f32>) -> f32 {
  let uv: vec2<f32> = (place - shape.window.xy) / (shape.window.z * 2.0) + 0.5;

  if (any(uv < vec2<f32>(0.0)) || any(uv >= vec2<f32>(1.0))) {
    return NOTHING * 2.0;
  }

  return textureLoad(heights, vec2<i32>(uv * shape.shape.x), 0).x;
}

// Returns the water's height at a world position, read through the water map's own window.
fn water_at(place: vec2<f32>) -> f32 {
  return top_down_height(water, shape.water_window, shape.shape.x, shape.shape.y, vec3<f32>(place.x, 0.0, place.y));
}

// Returns whether a disc is one level surface: every sample is within a tolerance of the centre's height, which grows
// with the radius.
fn is_level(centre: vec2<f32>, height: f32, radius: f32) -> bool {
  let reach: f32 = SITE_LEVEL.x + SITE_LEVEL.y * radius;
  let around: f32 = radius * SITE_MARGIN;

  for (var tap: u32 = 0u; tap < 32u; tap++) {
    let along: f32 = sqrt((f32(tap) + 0.5) / 32.0) * around;
    let angle: f32 = f32(tap) * GOLDEN_ANGLE;
    let there: f32 = lowest_at(centre + vec2<f32>(cos(angle), sin(angle)) * along);

    if (abs(there - height) > reach) {
      return false;
    }
  }

  return true;
}

// Returns whether water lies under a disc or within `SITE_SHORE.x` of its edge, no more than `SITE_SHORE.y` below its
// height.
fn is_near_water(centre: vec2<f32>, height: f32, radius: f32) -> bool {
  for (var ring: u32 = 0u; ring < 3u; ring++) {
    let along: f32 = (radius + SITE_SHORE.x) * f32(ring + 1u) / 3.0;

    for (var tap: u32 = 0u; tap < 12u; tap++) {
      let angle: f32 = f32(tap) * 0.5235988 + f32(ring) * 0.26;

      if (water_at(centre + vec2<f32>(cos(angle), sin(angle)) * along) > height - SITE_SHORE.y) {
        return true;
      }
    }
  }

  return false;
}

// Returns whether a dry spot lies within `DRY_SPOT_CLEARANCE` of a disc's edge.
fn is_near_dry_spot(centre: vec2<f32>, radius: f32) -> bool {
  let reach: f32 = radius + DRY_SPOT_CLEARANCE;

  for (var index: u32 = 0u; index < DRY_SPOT_PAIRS; index++) {
    let pair: vec4<f32> = shape.dry_spots[index];

    if (min(distance(centre, pair.xy), distance(centre, pair.zw)) < reach) {
      return true;
    }
  }

  return false;
}

// Finds a cell's site: its world position in `xy`, height in `z`, and the largest radius that fits in `w`, zero for
// none.
@compute @workgroup_size(8, 8)
fn cs_surface_sites(@builtin(global_invocation_id) id: vec3<u32>) {
  if (any(id.xy >= textureDimensions(sites))) {
    return;
  }

  let cell: f32 = shape.shape.z;
  let corner: vec2<f32> = shape.window.xy - shape.window.z;
  // The spot is hashed from the world cell, not from the map's corner, so moving the map by a fraction of a cell moves
  // no site.
  let world_cell: vec2<f32> = site_origin(corner, cell) + vec2<f32>(id.xy);
  let jitter: vec2<f32> = site_jitter(world_cell);
  let centre: vec2<f32> = (world_cell + 0.05 + jitter * 0.9) * cell;
  // First radius to try: each of the three largest for a third of the sites.
  let first: u32 = u32(fract(jitter.x * 7.31 + jitter.y * 3.17) * 3.0);
  let height: f32 = lowest_at(centre);
  var site: vec4<f32> = vec4<f32>(centre, height, 0.0);

  if (height > NOTHING) {
    for (var index: u32 = first; index < 4u; index++) {
      let radius: f32 = SITE_RADII[index];

      if (is_level(centre, height, radius) && !is_near_water(centre, height, radius)
        && !is_near_dry_spot(centre, radius)) {
        site.w = radius;

        break;
      }
    }
  }

  textureStore(sites, id.xy, site);
}

// Shares and limits that decide once a frame which sites hold a puddle, so every pixel of a puddle agrees. `SITE_SHARE`
// of the sites hold one at a puddles setting of 1 and nearly all at 2, varied by a regional noise and raised by a storm
// and by soaked ground.
//
// Only a few neighbours around a site may hold a puddle, lowest hash first, so no stretch gathers a lake. Puddles grow
// and shrink as they fill and drain, and `SITE_GROW_IN` ramps a site near the share or the neighbour limit instead of
// letting it pop.
const SITE_SHARE: f32 = 0.7;
const STORM_SHARE: f32 = 0.6;
const STORM_GROWTH: f32 = 0.15;
const SOAK_SHARE: f32 = 0.5;
const SITE_NEIGHBOURS: f32 = 3.0;
const SOAK_NEIGHBOURS: f32 = 3.0;
const SITE_GROW_IN: f32 = 0.15;
// Period of the regional noise in metres, its rotation off the cells' grid, and its effect on the share either way.
const REGION_TILE: f32 = 240.0;
const REGION_TURN: mat2x2<f32> = mat2x2<f32>(0.8, 0.6, -0.6, 0.8);
const REGION_SHAPE: f32 = 0.6;

// Returns the share of sites that hold a puddle around a position in renderer space.
fn share_at(spot: vec2<f32>) -> f32 {
  // The noise is laid out in the engine's axes, with `z` negated.
  let place: vec2<f32> = vec2<f32>(spot.x, -spot.y);
  let region: f32 = textureSampleLevel(region_noise, noise_sampler, REGION_TURN * place / REGION_TILE, 0.0).r;

  return SITE_SHARE * wet.puddles.y * (1.0 + (region - 0.5) * 2.0 * REGION_SHAPE) *
    (1.0 + STORM_SHARE * wet.puddle_state.z) * (1.0 + SOAK_SHARE * wet.puddle_state.w);
}

// Writes a cell's puddle: its site's position in `xy`, height in `z`, and this frame's radius in `w`, zero for none.
@compute @workgroup_size(8, 8)
fn cs_puddle_keep(@builtin(global_invocation_id) id: vec3<u32>) {
  let size: vec2<i32> = vec2<i32>(textureDimensions(puddles));

  if (any(vec2<i32>(id.xy) >= size)) {
    return;
  }

  let at: vec2<i32> = vec2<i32>(id.xy);
  let site: vec4<f32> = textureLoad(kept_sites, at, 0);
  let origin: vec2<f32> = site_origin(wet.surface.xy - wet.surface.z, wet.surface_shape.z);
  let rank: f32 = site_hash(origin + vec2<f32>(at)).x;
  let share: f32 = share_at(site.xy);
  var radius: f32 = 0.0;

  if (site.w > 0.0 && rank < share && wet.puddle_state.y > 0.0) {
    var before: f32 = 0.0;

    for (var y: i32 = -1; y <= 1; y++) {
      for (var x: i32 = -1; x <= 1; x++) {
        let other: vec2<i32> = at + vec2<i32>(x, y);

        if ((x == 0 && y == 0) || any(other < vec2<i32>(0)) || any(other >= size)) {
          continue;
        }

        let neighbour: vec4<f32> = textureLoad(kept_sites, other, 0);
        let other_rank: f32 = site_hash(origin + vec2<f32>(other)).x;

        // Count the neighbour by how far it has grown in, so the site gives way as smoothly.
        if (neighbour.w > 0.0 && other_rank < rank) {
          before += saturate((share_at(neighbour.xy) - other_rank) / SITE_GROW_IN);
        }
      }
    }

    let room: f32 = saturate(SITE_NEIGHBOURS + SOAK_NEIGHBOURS * wet.puddle_state.w + 1.0 - before);
    let growth: f32 = wet.puddle_state.y * (1.0 + STORM_GROWTH * wet.puddle_state.z);

    radius = site.w * growth * saturate((share - rank) / SITE_GROW_IN) * room;
  }

  textureStore(puddles, at, vec4<f32>(site.xyz, radius));
}

#import "common/noise"

// Top-down maps of the level around the camera, as `feature/lighting/shadows/top_down/top_down_map.rs` draws them: the
// height of the first thing over each column. The rain shadow map is one, and the level's surface without its trees
// another.

// Margins of the comparison with the first thing over a point's column.
//
// - `COVER_BIAS`: metres a point may stand under it and still take the rain. It covers the depth's error only, so a
//   wall's top just under a ceiling stays dry.
// - `COVER_OUT_TEXELS`: texels the point moves out along its surface's lean, so a wall asks what stands over the air
//   before it.
// - `COVER_SLOPE_TEXELS`: texels over which the surface's own rise by its slope is still allowed for, less that move.
// - `COVER_SLOPE_MOST`: largest slope counted.
const COVER_BIAS: f32 = 0.03;
const COVER_SLOPE_TEXELS: f32 = 1.5;
const COVER_SLOPE_MOST: f32 = 2.0;
const COVER_OUT_TEXELS: f32 = 1.5;
// Creep of rain under a cover: the largest drop in metres from a point to where the rain lands, and the range of the
// surface's upward facing over which creep grows from none to full. Water never creeps up a wall, which an overhead map
// cannot tell from a roof's edge.
const COVER_CREEP_DROP: f32 = 0.5;
const COVER_CREEP_UP: vec2<f32> = vec2<f32>(0.5, 0.8);
// Largest slant of the rain off the vertical, as a tangent (about 15 degrees), and the height in metres a cover must
// stand over a point before slanted rain gets in (`slanted_reached`).
const COVER_SLANT: f32 = 0.27;
const COVER_SLANT_FROM: f32 = 6.0;
const SLANT_TAPS: u32 = 24u;
// Metres between the three heights over the ground that the slanted rain's map holds shares for (`slanted_mapped`), and
// the metres past the lowest and the highest of them within which a point still takes theirs.
const SLANT_RISE: f32 = 3.0;
const SLANT_RISE_WITHIN: f32 = 1.5;
// Most cells of the map and its pyramid that a slanted path is followed through (`is_path_open`).
const PATH_CELLS: u32 = 96u;
// Taps that count the open sky about a covered point, on a golden-angle spiral over the creep's disc.
const COVER_TAPS: u32 = 12u;
const COVER_GOLDEN_ANGLE: f32 = 2.3999632;

// Returns the renderer-space height of the first thing over a column in a top-down map, or -1e9 outside the map.
//
// The map holds reversed depth, straight down from where it is seen. `window` is its centre in `x` and `z`, its half
// width, and the height it is seen from; `resolution` is its texels across, and `reach` the metres it reaches down.
fn top_down_height(map: texture_depth_2d, window: vec4<f32>, resolution: f32, reach: f32, column: vec3<f32>) -> f32 {
  let uv: vec2<f32> = vec2<f32>(column.x - window.x, column.z - window.y) / (window.z * 2.0) + 0.5;

  if (any(uv < vec2<f32>(0.0)) || any(uv >= vec2<f32>(1.0))) {
    return -1e9;
  }

  let texel: vec2<i32> = vec2<i32>(clamp(uv * resolution, vec2<f32>(0.0), vec2<f32>(resolution - 1.0)));

  return window.w - (1.0 - textureLoad(map, texel, 0)) * reach;
}

// Returns how open a point is to what falls straight down, from 0 to 1, by a map laid out as in `top_down_height`.
//
// Each of the four texels about the point is open when the point stands at most `bias` metres under the first thing
// there. They are blended bilinearly, so a cover's edge is a texel soft. A point outside the map is open.
fn top_down_open(
  map: texture_depth_2d,
  window: vec4<f32>,
  resolution: f32,
  reach: f32,
  point: vec3<f32>,
  bias: f32,
) -> f32 {
  let uv: vec2<f32> = vec2<f32>(point.x - window.x, point.z - window.y) / (window.z * 2.0) + 0.5;

  if (any(uv < vec2<f32>(0.0)) || any(uv >= vec2<f32>(1.0))) {
    return 1.0;
  }

  let at: vec2<f32> = uv * resolution - 0.5;
  let first: vec2<f32> = floor(at);
  let weight: vec2<f32> = at - first;
  let last: vec2<i32> = vec2<i32>(i32(resolution) - 1);
  var open: vec4<f32>;

  for (var corner: u32 = 0u; corner < 4u; corner++) {
    let texel: vec2<i32> = clamp(vec2<i32>(first) + vec2<i32>(i32(corner & 1u), i32(corner >> 1u)), vec2<i32>(0), last);
    let height: f32 = window.w - (1.0 - textureLoad(map, texel, 0)) * reach;

    open[corner] = select(0.0, 1.0, point.y + bias >= height);
  }

  return mix(mix(open.x, open.y, weight.x), mix(open.z, open.w, weight.x), weight.y);
}

// Returns whether a slanted fall reaches a point, by a map and its pyramid laid out as in `cover_reached`. `back` is
// the unit direction the fall comes from, which rises, `span` the metres of it looked over, and `bias` the metres it
// may pass under a cover's top.
//
// The path is followed up from the point, cell by cell. A cell whose highest thing it passes over is crossed whole and
// the next one taken twice as wide; any other is split, down to a texel, so the path misses no cover however thin. The
// map holds only the top of a thing, so all under it counts as solid and nothing slants in under a roof's edge. What
// lies outside the map is open.
fn is_path_open(
  map: texture_depth_2d,
  pyramid: texture_2d<f32>,
  window: vec4<f32>,
  shape: vec2<f32>,
  point: vec3<f32>,
  back: vec3<f32>,
  span: f32,
  bias: f32,
) -> bool {
  let texel: f32 = window.z * 2.0 / shape.x;
  let start: vec2<f32> = (point.xz - window.xy + window.z) / texel;
  // Texels crossed per metre of the path, never zero, so a straight fall leaves its column only far past `span`.
  let across: vec2<f32> = select(back.xz / texel, vec2<f32>(1e-6), abs(back.xz) < vec2<f32>(1e-6));
  let levels: i32 = i32(textureNumLevels(pyramid));
  var along: f32 = 0.0;
  // 0 is the map itself, and each level past it the pyramid's one before.
  var level: i32 = 0;

  for (var step: u32 = 0u; step < PATH_CELLS && along < span; step++) {
    let at: vec2<f32> = start + across * along;

    if (any(at < vec2<f32>(0.0)) || any(at >= vec2<f32>(shape.x))) {
      return true;
    }

    let size: f32 = exp2(f32(level));
    let cell: vec2<f32> = floor(at / size);
    var highest: f32;

    if (level == 0) {
      highest = textureLoad(map, vec2<i32>(cell), 0);
    } else {
      highest = textureLoad(pyramid, vec2<i32>(cell), level - 1).y;
    }

    // Reversed: the highest thing has the largest depth. The path rises, so it is lowest where it enters the cell.
    if (point.y + back.y * along + bias >= window.w - (1.0 - highest) * shape.y) {
      let edge: vec2<f32> = (cell + step_up(across)) * size;
      let leaving: vec2<f32> = (edge - start) / across;

      // A hundredth of a texel past the edge, so the next cell is the one beyond it.
      along = max(min(leaving.x, leaving.y), along) + 0.01 / length(across);
      level = min(level + 1, levels);
    } else if (level == 0) {
      return false;
    } else {
      level -= 1;
    }
  }

  return true;
}

// Returns 1 on each axis along which a direction rises and 0 on the others.
fn step_up(direction: vec2<f32>) -> vec2<f32> {
  return select(vec2<f32>(0.0), vec2<f32>(1.0), direction > vec2<f32>(0.0));
}

// Returns the share of what falls straight down that reaches a point, by a top-down map and its pyramid
// (`feature/scene/pyramid/cover_pyramid.rs`). `shape` is the map's texels across and the metres it reaches down.
//
// An open point takes all of it (`top_down_open`). A covered surface facing up takes twice the open share of the sky
// within `creep` metres, at most all, counting only landings within `COVER_CREEP_DROP` under it. It is thus wet at a
// cover's edge, dry `creep` under it, and wet throughout under a cover narrower than twice `creep`.
//
// The pyramid first tells whether everything or nothing about the point is covered, so only points near a cover's edge
// count taps. `noise`, from 0 to 1, turns them. `slanted_rain` holds the slanted rain's shares near the
// ground (`slanted_mapped`).
fn cover_reached(
  map: texture_depth_2d,
  pyramid: texture_2d<f32>,
  slanted_rain: texture_2d<f32>,
  window: vec4<f32>,
  shape: vec2<f32>,
  surface: vec3<f32>,
  normal: vec3<f32>,
  creep: f32,
  noise: f32,
) -> f32 {
  let texel: f32 = window.z * 2.0 / shape.x;
  let across: f32 = length(normal.xz);
  let slope: f32 = select(COVER_SLOPE_MOST, min(across / max(normal.y, 1e-3), COVER_SLOPE_MOST), normal.y > 0.0);
  let point: vec3<f32> = surface + vec3<f32>(normal.x, 0.0, normal.z) * (texel * COVER_OUT_TEXELS);
  let bias: f32 = COVER_BIAS + texel * slope * max(COVER_SLOPE_TEXELS - COVER_OUT_TEXELS * across, 0.0);
  let own: f32 = top_down_open(map, window, shape.x, shape.y, point, bias);
  let spread: f32 = creep * smoothstep(COVER_CREEP_UP.x, COVER_CREEP_UP.y, normal.y);

  if (own >= 1.0) {
    return own;
  }

  let slanted: f32 = slanted_mapped(map, pyramid, slanted_rain, window, shape, point);

  if (slanted >= 1.0 || spread <= texel) {
    return max(own, slanted);
  }

  let limit: f32 = point.y + bias;
  let deepest: f32 = point.y - COVER_CREEP_DROP;
  // The surroundings are all open within the drop, all covered, or open only far below.
  let around: vec2<f32> = cover_heights(pyramid, window, shape, point.xz, spread);
  let bottom: f32 = around.x;
  let top: f32 = around.y;

  if (top <= limit && bottom >= deepest) {
    return 1.0;
  }

  if (bottom > limit || top < deepest) {
    return max(own, slanted);
  }

  var open: f32 = 0.0;

  // Half the taps open let all of it in, so no more are taken.
  for (var tap: u32 = 0u; tap < COVER_TAPS && 2.0 * open < f32(COVER_TAPS); tap++) {
    let along: f32 = sqrt((f32(tap) + 0.5) / f32(COVER_TAPS)) * spread;
    let turn: f32 = f32(tap) * COVER_GOLDEN_ANGLE + noise * 6.2831853;
    let column: vec3<f32> = point + vec3<f32>(cos(turn) * along, 0.0, sin(turn) * along);

    let landing: f32 = top_down_height(map, window, shape.x, shape.y, column);

    open += select(0.0, 1.0, landing <= limit && landing >= deepest);
  }

  return max(max(own, slanted), saturate(2.0 * open / f32(COVER_TAPS)));
}

// Returns heights that bound the first things over the columns within `reach` metres of a point of the map: none is
// under `x` or over `y`.
fn cover_heights(
  pyramid: texture_2d<f32>,
  window: vec4<f32>,
  shape: vec2<f32>,
  column: vec2<f32>,
  reach: f32,
) -> vec2<f32> {
  let texel: f32 = window.z * 2.0 / shape.x;
  // Two by two texels of this level hold every column within the reach.
  let levels: i32 = i32(textureNumLevels(pyramid));
  let level: i32 = clamp(i32(ceil(log2(2.0 * reach / texel))) - 1, 0, levels - 1);
  let span: f32 = texel * exp2(f32(level + 1));
  let first: vec2<i32> = vec2<i32>(floor((column - window.xy + window.z - reach) / span));
  let last: vec2<i32> = vec2<i32>(textureDimensions(pyramid, level)) - 1;
  var lowest: f32 = 1.0;
  var highest: f32 = 0.0;

  for (var corner: u32 = 0u; corner < 4u; corner++) {
    let at: vec2<i32> = clamp(first + vec2<i32>(i32(corner & 1u), i32(corner >> 1u)), vec2<i32>(0), last);
    let range: vec2<f32> = textureLoad(pyramid, at, level).xy;

    lowest = min(lowest, range.x);
    highest = max(highest, range.y);
  }

  // Reversed: the highest thing has the largest depth.
  return window.w - (1.0 - vec2<f32>(lowest, highest)) * shape.y;
}

// Returns the share of slanted rain that reaches a point of the map (`slanted_reached`), read from `slanted_rain` where
// the point is not far over the ground.
//
// Over the map's square, `slanted_rain` holds the ground's height, then the shares there and one and two `SLANT_RISE`
// over it (`feature/weather/wet/slanted_rain/slanted_rain_map.rs`). They are blended by the point's height and over the
// four texels about it. A point past their heights at any of these, as under a bridge or in a crown, has its share
// searched for instead. A frame without the level's surface binds a single texel, which holds nothing.
fn slanted_mapped(
  map: texture_depth_2d,
  pyramid: texture_2d<f32>,
  slanted_rain: texture_2d<f32>,
  window: vec4<f32>,
  shape: vec2<f32>,
  point: vec3<f32>,
) -> f32 {
  let last: vec2<i32> = vec2<i32>(textureDimensions(slanted_rain)) - 1;
  let at: vec2<f32> = ((point.xz - window.xy) / (window.z * 2.0) + 0.5) * vec2<f32>(last + 1) - 0.5;
  let first: vec2<f32> = floor(at);
  let weight: vec2<f32> = at - first;
  var rises: vec4<f32>;
  var shares: vec4<f32>;

  for (var corner: u32 = 0u; corner < 4u; corner++) {
    let texel: vec2<i32> = vec2<i32>(first) + vec2<i32>(i32(corner & 1u), i32(corner >> 1u));
    let mapped: vec4<f32> = textureLoad(slanted_rain, clamp(texel, vec2<i32>(0), last), 0);
    let rise: f32 = (point.y - mapped.x) / SLANT_RISE;

    rises[corner] = rise;
    shares[corner] = mix(mix(mapped.y, mapped.z, saturate(rise)), mapped.w, saturate(rise - 1.0));
  }

  let within: f32 = SLANT_RISE_WITHIN / SLANT_RISE;

  if (last.x == 0 || any(rises < vec4<f32>(-within)) || any(rises > vec4<f32>(2.0 + within))) {
    return slanted_reached(map, pyramid, window, shape, point);
  }

  return mix(mix(shares.x, shares.y, weight.x), mix(shares.z, shares.w, weight.x), weight.y);
}

// Returns the share of slanted rain that reaches a point under a high cover, from 0 to 1.
//
// A cover more than `COVER_SLANT_FROM` metres over the point lets rain in from the open sky within `COVER_SLANT` times
// the height past that. The result is twice the share of `SLANT_TAPS` taps in that reach with nothing higher than
// `COVER_SLANT_FROM` over the point, at most one. The taps are the same for every pixel, so there is no grain. The
// height is above any room's ceiling because the map sees no walls.
//
// The pyramid first tells whether all about the point is covered that high, as under a wood's closed crowns.
fn slanted_reached(
  map: texture_depth_2d,
  pyramid: texture_2d<f32>,
  window: vec4<f32>,
  shape: vec2<f32>,
  point: vec3<f32>,
) -> f32 {
  let cover: f32 = top_down_height(map, window, shape.x, shape.y, point);
  let reach: f32 = (cover - point.y - COVER_SLANT_FROM) * COVER_SLANT;

  if (reach <= 0.0) {
    return 0.0;
  }

  // What lies outside the map is open, which the pyramid does not hold.
  let is_inside: bool = all(abs(point.xz - window.xy) + reach < vec2<f32>(window.z));

  if (is_inside && cover_heights(pyramid, window, shape, point.xz, reach).x >= point.y + COVER_SLANT_FROM) {
    return 0.0;
  }

  var open: f32 = 0.0;

  // Half the taps open let all of it in, so no more are taken.
  for (var tap: u32 = 0u; tap < SLANT_TAPS && 2.0 * open < f32(SLANT_TAPS); tap++) {
    let along: f32 = sqrt((f32(tap) + 0.5) / f32(SLANT_TAPS)) * reach;
    let turn: f32 = f32(tap) * COVER_GOLDEN_ANGLE;
    let column: vec3<f32> = point + vec3<f32>(cos(turn) * along, 0.0, sin(turn) * along);

    open += select(0.0, 1.0, top_down_height(map, window, shape.x, shape.y, column) < point.y + COVER_SLANT_FROM);
  }

  return saturate(2.0 * open / f32(SLANT_TAPS));
}

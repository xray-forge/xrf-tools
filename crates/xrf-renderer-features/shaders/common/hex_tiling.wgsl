// Hex tiling (Mikkelsen, "Practical Real-Time Hex-Tiling", JCGT 11(3), 2022, and its sample code `hextile-demo`, MIT).
//
// A texture is read in three copies, each turned and shifted at random about a corner of the hexagon grid's triangle
// under the coordinate, and blended by how near each corner lies, so its repeats never line up. The grid, the corners'
// centres and the weights are the demo's. The turns and shifts come from Hoskins's hash (`hash22`) instead of the
// demo's sine, whose randomness fades at the large coordinates of terrain details.

#import "common/noise"

// Weight of each copy's brightness in the blend, so the brighter copy shows through where two meet (`g_fallOffContrast`
// of Mikkelsen's demo). The caller sets the sharpness (`hex_weights`).
const HEX_BRIGHTNESS_SHARE: f32 = 0.6;

// Grid scale, `2√3`, and the skew onto equilateral triangles and back (`gridToSkewedGrid` and `invSkewMat` of the
// demo).
const HEX_GRID_SCALE: f32 = 3.4641016;
const HEX_SKEW: vec2<f32> = vec2<f32>(0.57735027, 1.15470054);
const HEX_UNSKEW: vec2<f32> = vec2<f32>(0.5, 0.8660254);

const HEX_PI: f32 = 3.14159265;

// Copy of the texture that reads `uv` at `turn · uv + shift`; `turn` is a cosine and a sine.
struct HexCopy {
  turn: vec2<f32>,
  shift: vec2<f32>,
};

// Three copies about a coordinate, and the nearness of each one's corner as the triangle's barycentric weights.
struct HexTiles {
  first: HexCopy,
  second: HexCopy,
  third: HexCopy,
  nearness: vec3<f32>,
};

// Returns the copy that leaves a coordinate unchanged.
fn hex_unmoved() -> HexCopy {
  return HexCopy(vec2<f32>(1.0, 0.0), vec2<f32>(0.0));
}

// Returns the copies about `uv` on a grid `rate` times as dense as the demo's. Each is turned by up to `turning` of a
// half turn either way; zero keeps them upright, for a directional texture.
fn hex_tiles(uv: vec2<f32>, rate: f32, turning: f32) -> HexTiles {
  let grid: vec2<f32> = uv * (rate * HEX_GRID_SCALE);
  let skewed: vec2<f32> = vec2<f32>(grid.x - HEX_SKEW.x * grid.y, HEX_SKEW.y * grid.y);
  let base: vec2<f32> = floor(skewed);
  let within: vec2<f32> = skewed - base;
  let rest: f32 = 1.0 - within.x - within.y;
  // A negative rest is the triangle's upper half, with mirrored corners and weights.
  let upper: f32 = select(0.0, 1.0, rest <= 0.0);
  let sign: f32 = 2.0 * upper - 1.0;

  return HexTiles(
    hex_copy_at(base + vec2<f32>(upper, upper), rate, turning),
    hex_copy_at(base + vec2<f32>(upper, 1.0 - upper), rate, turning),
    hex_copy_at(base + vec2<f32>(1.0 - upper, upper), rate, turning),
    vec3<f32>(-rest * sign, upper - within.y * sign, upper - within.x * sign),
  );
}

// Returns the copy of a grid corner, turned about the corner's centre and shifted, both at random.
fn hex_copy_at(corner: vec2<f32>, rate: f32, turning: f32) -> HexCopy {
  let centre: vec2<f32> = vec2<f32>(corner.x + HEX_UNSKEW.x * corner.y, HEX_UNSKEW.y * corner.y) /
    (rate * HEX_GRID_SCALE);
  let angle: f32 = (hash22(corner + vec2<f32>(37.0, 17.0)).x * 2.0 - 1.0) * HEX_PI * turning;
  let turn: vec2<f32> = vec2<f32>(cos(angle), sin(angle));

  return HexCopy(turn, centre + hash22(corner) - hex_turned(turn, centre));
}

// Turns a direction as a copy turns its coordinates. `hex_unturned` turns it back.
fn hex_turned(turn: vec2<f32>, direction: vec2<f32>) -> vec2<f32> {
  return vec2<f32>(turn.x * direction.x - turn.y * direction.y, turn.y * direction.x + turn.x * direction.y);
}

fn hex_unturned(turn: vec2<f32>, direction: vec2<f32>) -> vec2<f32> {
  return vec2<f32>(turn.x * direction.x + turn.y * direction.y, turn.x * direction.y - turn.y * direction.x);
}

// Maps a coordinate into a copy. `hex_along` maps a direction, such as a derivative or a parallax march's reach, and
// `hex_back` maps a direction read in the copy back to the surface, such as a normal's tangent part.
fn hex_at(copy: HexCopy, uv: vec2<f32>) -> vec2<f32> {
  return hex_turned(copy.turn, uv) + copy.shift;
}

fn hex_along(copy: HexCopy, direction: vec2<f32>) -> vec2<f32> {
  return hex_turned(copy.turn, direction);
}

fn hex_back(copy: HexCopy, direction: vec2<f32>) -> vec2<f32> {
  return hex_unturned(copy.turn, direction);
}

// Returns one of the three copies by its index.
fn hex_copy(tiles: HexTiles, index: u32) -> HexCopy {
  switch index {
    case 0u: {
      return tiles.first;
    }
    case 1u: {
      return tiles.second;
    }
    default: {
      return tiles.third;
    }
  }
}

// Returns the index of the copy with the nearest corner, which shows alone across most of a hexagon.
fn hex_nearest(tiles: HexTiles) -> u32 {
  let near: vec3<f32> = tiles.nearness;

  return select(select(2u, 1u, near.y >= near.z), 0u, near.x >= near.y && near.x >= near.z);
}

// Share under which a copy changes no 8-bit value of the blend: half a step.
const HEX_SHARE_LEAST: f32 = 1.0 / 510.0;

// Returns which copies can show at `sharpness`, so the others are not read.
//
// Brightness scales a copy's weight from `1 - HEX_BRIGHTNESS_SHARE` (black) to 1 (white), so a copy's share is largest
// when it reads white and the others black. A copy still under `HEX_SHARE_LEAST` then is skipped. The nearest always
// shows.
fn hex_shown(tiles: HexTiles, sharpness: f32) -> vec3<bool> {
  let reach: vec3<f32> = pow(max(tiles.nearness, vec3<f32>(0.0)), vec3<f32>(sharpness));
  let rest: vec3<f32> = vec3<f32>(reach.x + reach.y + reach.z) - reach;
  let most: vec3<f32> = reach / max(reach + (1.0 - HEX_BRIGHTNESS_SHARE) * rest, vec3<f32>(1e-6));

  return most >= vec3<f32>(HEX_SHARE_LEAST);
}

// Returns the weight of each copy, summing to one over the copies `shown`: its nearness raised to `sharpness` (the
// demo's `g_exp`, seven), times the share of its luminance in `brightness`.
fn hex_weights(tiles: HexTiles, shown: vec3<bool>, brightness: vec3<f32>, sharpness: f32) -> vec3<f32> {
  let shares: vec3<f32> = select(vec3<f32>(0.0), mix(vec3<f32>(1.0), brightness, HEX_BRIGHTNESS_SHARE), shown) *
    pow(max(tiles.nearness, vec3<f32>(0.0)), vec3<f32>(sharpness));

  return shares / max(shares.x + shares.y + shares.z, 1e-6);
}

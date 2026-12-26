// Rings left by the refractive drops where they land (`feature/effects/rain/rings/rain_rings.rs`), in a wrapping tile
// of the level seen from above that the drops' columns repeat over.
//
// A texel holds the water's tilt in renderer `x` and `z`, then the tilt's square, so a coarser level keeps the lost
// tilt as variance, then the part of that square made by landings in water. Inside the drops' square each ring is a
// visible landing and only those in water ring; past it the tile repeats and every ring shows.

// Share of the rings' reach they show at full strength over, fading out over the rest.
const RINGS_FULL: f32 = 0.8;

// Distance in from the edge of the drops' square over which its rings blend to the tile's repeats, in metres.
const RINGS_SQUARE_EDGE: f32 = 1.0;

// Layout of the rings: the side of the tile and of the drops' square, zero where no drops draw rings; the rings' reach
// from the eye, both in metres; and the square's centre from the eye, in renderer `x` and `z`.
struct RainRingsSetup {
  tile: f32,
  reach: f32,
  aim: vec2<f32>,
};

// Rings at a place: their tilt, the variance removed by filtering, their strength, and the share of the place inside
// the drops' square.
struct RainRings {
  tilt: vec2<f32>,
  variance: f32,
  share: f32,
  seen: f32,
};

// Reads the rings' first level at `uv` as a cubic B-spline through four bilinear taps (Sigg and Hadwiger, "Fast
// Third-Order Texture Filtering", GPU Gems 2). A bilinear read's slope breaks at texel edges, which a mirror bent by
// the tilt shows as squares once a texel spans several pixels.
fn smooth_rain_rings(rings: texture_2d<f32>, rings_sampler: sampler, uv: vec2<f32>) -> vec4<f32> {
  let size: vec2<f32> = vec2<f32>(textureDimensions(rings));
  let at: vec2<f32> = uv * size - 0.5;
  let base: vec2<f32> = floor(at);
  let f: vec2<f32> = at - base;
  let f2: vec2<f32> = f * f;
  let f3: vec2<f32> = f2 * f;
  let w0: vec2<f32> = (1.0 - 3.0 * f + 3.0 * f2 - f3) / 6.0;
  let w1: vec2<f32> = (4.0 - 6.0 * f2 + 3.0 * f3) / 6.0;
  let w3: vec2<f32> = f3 / 6.0;
  let near: vec2<f32> = w0 + w1;
  let far: vec2<f32> = 1.0 - near;
  let low: vec2<f32> = (base - 0.5 + w1 / near) / size;
  let high: vec2<f32> = (base + 1.5 + w3 / far) / size;

  return (textureSampleLevel(rings, rings_sampler, vec2<f32>(low.x, low.y), 0.0) * near.x +
    textureSampleLevel(rings, rings_sampler, vec2<f32>(high.x, low.y), 0.0) * far.x) * near.y +
    (textureSampleLevel(rings, rings_sampler, vec2<f32>(low.x, high.y), 0.0) * near.x +
    textureSampleLevel(rings, rings_sampler, vec2<f32>(high.x, high.y), 0.0) * far.x) * far.y;
}

// Returns the rings at a `place` in renderer `x` and `z`, up to the setup's reach across the ground from the `eye`.
//
// They are filtered evenly over the larger of the gradients `across` and `down`, so distant rings soften into the
// variance instead of grain, and blend to `smooth_rain_rings` as a texel of the first level grows from one pixel to
// two. Inside the drops' square only the tilt made by landings in water is kept, so a drop on the ground beside a
// puddle sends no ring across it.
fn read_rain_rings(rings: texture_2d<f32>, rings_sampler: sampler, setup: RainRingsSetup, eye: vec2<f32>,
  place: vec2<f32>, across: vec2<f32>, down: vec2<f32>) -> RainRings {
  let tile: f32 = setup.tile;
  let distance: f32 = length(place - eye);

  if (tile <= 0.0 || distance >= setup.reach) {
    return RainRings(vec2<f32>(0.0), 0.0, 0.0, 0.0);
  }

  let footprint: f32 = max(length(across), length(down)) / tile;
  let uv: vec2<f32> = place / tile;
  var texel: vec4<f32> = textureSampleGrad(rings, rings_sampler, uv, vec2<f32>(footprint, 0.0),
    vec2<f32>(0.0, footprint));
  // Pixels a texel of the first level spans, less one: zero where the level is not magnified.
  let magnified: f32 = saturate(1.0 / max(footprint * f32(textureDimensions(rings).x), 1e-6) - 1.0);

  if (magnified > 0.0) {
    texel = mix(texel, smooth_rain_rings(rings, rings_sampler, uv), magnified);
  }

  let from_square: vec2<f32> = abs(place - eye - setup.aim);
  let seen: f32 = 1.0 - smoothstep(tile * 0.5 - RINGS_SQUARE_EDGE, tile * 0.5, max(from_square.x, from_square.y));
  let kept: f32 = mix(1.0, saturate(texel.w / max(texel.z, 1e-12)), seen);

  return RainRings(texel.xy * kept, max(texel.z - dot(texel.xy, texel.xy), 0.0) * kept,
    smoothstep(setup.reach, setup.reach * RINGS_FULL, distance), seen);
}

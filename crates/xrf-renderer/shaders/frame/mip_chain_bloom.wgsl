#import "common/camera"
#import "common/display_transform"
#import "common/lighting"
#import "common/fullscreen"

// Mip-chain bloom, built from the resolved image instead of the engine's high part:
// 1. The image is blurred to half size by a Gaussian across and down.
// 2. Its bright parts are raised to the threshold's power, the sky's scaled, and self-lit surfaces added.
// 3. It is halved six times and doubled back, each doubling adding the halving of its source's size.
// 4. The colours are split a few pixels apart, lifted, tonemapped and saturated.
//
// The present pass screens the result over the frame. Alpha carries the self-lit share through every stage.

// A stage's source, the halving a doubling adds, their sampler, the frame's depth and flags, and the stage's sizes,
// spread and strengths.
#import "generated/frame/mip_chain_bloom"

// Deviation of the half-size Gaussian in half-size texels, and its reads on each side.
const BLUR_SIGMA: f32 = 2.5;
const BLUR_REACH: i32 = 3;
// Bloom added by a self-lit surface at the brightest fill, in its own colour; a dimmer fill adds in proportion.
const SELF_LIT: f32 = 0.25;
// Offsets of the red and the blue in the finish, in frame pixels.
const RED_SHIFT: vec2<f32> = vec2<f32>(4.5, 5.3);
const BLUE_SHIFT: vec2<f32> = vec2<f32>(-3.2, -4.1);
// Luminance weights of the vibrance, `LUMINANCE_VECTOR`.
const LUMINANCE: vec3<f32> = vec3<f32>(0.3, 0.38, 0.22);

// Returns the source's texel under a point, unfiltered. The scene is read as the display shows it, so the bloom grows
// from the visible picture under every display. `scene_shown` would not do: it encodes after the tonemap, where the
// authored levels' display encodes before it.
fn read_nearest(at: vec2<f32>) -> vec3<f32> {
  let size: vec2<i32> = vec2<i32>(textureDimensions(source));
  let texel: vec2<i32> = clamp(vec2<i32>(floor(at * vec2<f32>(size))), vec2<i32>(0), size - 1);

  let held: vec3<f32> = textureLoad(source, texel, 0).rgb;

  return select(held, shown_for_display(held, lighting.display), bloom.spread.w > 0.5);
}

fn sample_at(image: texture_2d<f32>, at: vec2<f32>) -> vec4<f32> {
  return textureSampleLevel(image, source_sampler, at, 0.0);
}

// Returns the self-lit fill of a frame texel relative to the brightest (`EMISSIVE_LIGHT`), or zero for a surface that
// is lit normally. The G-buffer keeps it in the sun channel of a self-lit texel. The texel is clamped to the frame.
fn self_lit(texel: vec2<i32>) -> f32 {
  let last: vec2<i32> = vec2<i32>(bloom.size.zw) - 1;
  let material: vec4<f32> = textureLoad(material_target, clamp(texel, vec2<i32>(0), last), 0);

  return select(0.0, material.y, has_gbuffer_flag(material.a, GBUFFER_FLAG_EMISSIVE));
}

// Blurs to half the frame's size along one axis with seven unfiltered reads, one half-size texel apart.
@fragment
fn fs_bloom_blur(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let uv: vec2<f32> = in.clip.xy / bloom.size.xy;
  var sum: vec3<f32> = vec3<f32>(0.0);
  var total: f32 = 0.0;

  for (var index: i32 = -BLUR_REACH; index <= BLUR_REACH; index++) {
    let weight: f32 = exp(-0.5 * f32(index * index) / (BLUR_SIGMA * BLUR_SIGMA));

    sum += read_nearest(uv + f32(index) * bloom.spread.xy) * weight;
    total += weight;
  }

  return vec4<f32>(sum / total, 1.0);
}

// Returns the fog in front of a frame texel, 1 where nothing is drawn. The texel is clamped to the frame.
fn fogged_at(texel: vec2<i32>) -> f32 {
  let last: vec2<i32> = vec2<i32>(bloom.size.zw) - 1;
  let at: vec2<i32> = clamp(texel, vec2<i32>(0), last);
  let depth: f32 = textureLoad(depth_target, at, 0);

  return select(fog_amount(lighting, camera_view_position(vec2<f32>(at) + 0.5, depth)), 1.0, depth <= 0.0);
}

// Builds the bloom's source: the blurred scene raised to the threshold's power, with the sky scaled by its share, plus
// the self-lit surfaces in the scene's own colour.
//
// A self-lit surface adds by its coverage of the four frame texels and by its fill, so a dim `selflightl` artefact
// glows a sixteenth as much as a `selflight` lamp shade. That share goes to alpha. Fog counts as sky by its amount, so
// far ground that fades into the sky blooms like it. The depth and the flags are jittered while the image is resolved,
// so both are averaged over the four texels, which keeps edges from flickering.
@fragment
fn fs_bloom_build(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let uv: vec2<f32> = in.clip.xy / bloom.size.xy;
  let corner: vec2<i32> = vec2<i32>(floor(uv * bloom.size.zw - 0.5));
  let fogged: f32 = (fogged_at(corner) + fogged_at(corner + vec2<i32>(1, 0)) + fogged_at(corner + vec2<i32>(0, 1)) +
    fogged_at(corner + vec2<i32>(1, 1))) / 4.0;
  let shown: vec3<f32> = sample_at(source, uv).rgb;
  var result: vec3<f32> = shown * mix(1.0, bloom.strengths.z, fogged);

  result = pow(abs(result), vec3<f32>(bloom.strengths.x));

  let covered: f32 = (self_lit(corner) + self_lit(corner + vec2<i32>(1, 0)) + self_lit(corner + vec2<i32>(0, 1)) +
    self_lit(corner + vec2<i32>(1, 1))) / 4.0;
  let added: f32 = covered * SELF_LIT;

  return vec4<f32>(saturate(result + saturate(shown) * added), added * 3.0);
}

// Halves the source: its centre at weight 4 and four diagonal neighbours, half a target texel times the spread away.
@fragment
fn fs_bloom_halve(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let uv: vec2<f32> = in.clip.xy / bloom.size.xy;
  let spread: vec2<f32> = 0.5 / bloom.size.xy * bloom.spread.z;
  let around: vec4<f32> = sample_at(source, uv + vec2<f32>(-spread.x, spread.y)) + sample_at(source, uv + spread) +
    sample_at(source, uv + vec2<f32>(spread.x, -spread.y)) + sample_at(source, uv - spread);

  return (sample_at(source, uv) * 4.0 + around) / 8.0;
}

// Doubles the source: nine reads around the point, a target texel times the spread apart, plus four reads of the
// halving of the source's size.
@fragment
fn fs_bloom_double(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let uv: vec2<f32> = in.clip.xy / bloom.size.xy;
  let spacing: vec2<f32> = 1.0 / bloom.size.xy * bloom.spread.z;
  var sum: vec4<f32> = vec4<f32>(0.0);

  for (var y: i32 = -1; y <= 1; y++) {
    for (var x: i32 = -1; x <= 1; x++) {
      sum += sample_at(source, uv + vec2<f32>(f32(x), f32(y)) * spacing);
    }
  }

  sum += sample_at(coarser, uv + vec2<f32>(0.0, spacing.y)) + sample_at(coarser, uv - vec2<f32>(spacing.x, 0.0)) +
    sample_at(coarser, uv + vec2<f32>(spacing.x, 0.0)) + sample_at(coarser, uv - vec2<f32>(0.0, spacing.y));

  return saturate(sum / 13.0);
}

// Applies Hable's filmic curve (`Uncharted2`) at an exposure, scaled to map a linear white of 11.2 to 1.
fn filmic(color: vec3<f32>, exposure: f32) -> vec3<f32> {
  let a: f32 = 0.15;
  let b: f32 = 0.5;
  let c: f32 = 0.1;
  let d: f32 = 0.2;
  let e: f32 = 0.02;
  let f: f32 = 0.3;
  let w: f32 = 11.2;
  let white: f32 = 1.0 / (((w * (a * w + c * b) + d * e) / (w * (a * w + b) + d * f)) - e / f);
  let x: vec3<f32> = color * exposure;

  return (((x * (a * x + c * b) + d * e) / (x * (a * x + b) + d * f)) - e / f) * white;
}

// Finishes the bloom: reads red and blue a few frame pixels from green, takes the square root, lifts self-lit parts,
// then tonemaps and saturates.
@fragment
fn fs_bloom_finish(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let uv: vec2<f32> = in.clip.xy / bloom.size.xy;
  let frame: vec2<f32> = bloom.size.zw;
  let centre: vec4<f32> = sample_at(source, uv);
  var glow: vec4<f32> = vec4<f32>(sample_at(source, uv + RED_SHIFT / frame).r, centre.g,
    sample_at(source, uv + BLUE_SHIFT / frame).b, centre.a);

  glow = sqrt(abs(glow));

  let lifted: vec3<f32> = saturate(glow.rgb * (1.0 + glow.a));
  let toned: vec3<f32> = filmic(lifted, bloom.strengths.y);

  return vec4<f32>(mix(vec3<f32>(dot(toned, LUMINANCE)), toned, bloom.strengths.w), 1.0);
}

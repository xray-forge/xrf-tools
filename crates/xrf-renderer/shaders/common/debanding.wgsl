#import "common/display_transform"

// Debanding: averages a pixel with four neighbours scattered around it where neither they nor their mean differ from it
// by more than `DEBAND_THRESHOLD`, so eight-bit bands blend and edges stay.
//
// Each pass reads further out, by a radius and a direction drawn from noise. Reads of linear light are tonemapped
// first, so the compared steps are the displayed ones.

// Largest difference of a neighbour or the mean from the pixel that still blends: ten eight-bit steps.
const DEBAND_THRESHOLD: f32 = 0.039215;

fn deband_wrap(value: f32) -> f32 {
  return value - floor(value / 289.0) * 289.0;
}

// Returns a permutation of the integers below 289, by a polynomial.
fn deband_permute(value: f32) -> f32 {
  return deband_wrap((value * 34.0 + 1.0) * value);
}

// Returns a hash of the coordinates that changes with `time`, from 0 to 0.25.
fn deband_noise(uv: vec2<f32>, time: f32) -> f32 {
  return fract(sin(dot(uv, vec2<f32>(12.0, 78.0) + time)) * 43758.0) * 0.25;
}

// Reads the image as `display` shows it (`shown_for_display`).
fn deband_read(image: texture_2d<f32>, image_sampler: sampler, uv: vec2<f32>, display: vec4<f32>) -> vec3<f32> {
  return shown_for_display(textureSampleLevel(image, image_sampler, uv, 0.0).rgb, display);
}

// Runs one pass: blends in the four diagonal neighbours `offset` away by how close they and their mean are to the
// colour.
fn deband_pass(image: texture_2d<f32>, image_sampler: sampler, color: vec3<f32>, uv: vec2<f32>, offset: vec2<f32>,
  display: vec4<f32>) -> vec3<f32> {
  let first: vec3<f32> = deband_read(image, image_sampler, uv + offset, display);
  let second: vec3<f32> = deband_read(image, image_sampler, uv - offset, display);
  let third: vec3<f32> = deband_read(image, image_sampler, uv + vec2<f32>(-offset.x, offset.y), display);
  let fourth: vec3<f32> = deband_read(image, image_sampler, uv + vec2<f32>(offset.x, -offset.y), display);
  let mean: vec3<f32> = (first + second + third + fourth) / 4.0;
  let widest: vec3<f32> = max(max(abs(color - first), abs(color - second)), max(abs(color - third), abs(color - fourth)));
  let blend: vec3<f32> = saturate((1.0 - abs(color - mean) / DEBAND_THRESHOLD) * 3.0) *
    saturate((1.0 - widest / DEBAND_THRESHOLD) * 3.0);

  return mix(color, mean, blend);
}

// Returns the displayed colour at `uv` debanded over `passes` passes, reaching at most `radius` pixels of size `pixel`.
// The noise turns with `time`.
fn debanded(image: texture_2d<f32>, image_sampler: sampler, color: vec3<f32>, uv: vec2<f32>, pixel: vec2<f32>,
  passes: u32, radius: f32, time: f32, display: vec4<f32>) -> vec3<f32> {
  var noise: f32 = deband_permute(deband_permute(deband_permute(uv.x) + uv.y) + deband_noise(uv, time));
  let direction: vec2<f32> = vec2<f32>(cos(noise), sin(noise));
  var result: vec3<f32> = color;

  for (var index: u32 = 1u; index <= passes; index++) {
    noise = deband_permute(noise);

    let reach: f32 = f32(index) / f32(passes);

    result = deband_pass(image, image_sampler, result, uv, noise * 0.0033 * radius * reach * reach * pixel * direction,
      display);
  }

  return result;
}

#import "common/fullscreen"

// The engine's bloom (`phase_bloom`): the frame's high part averaged into a 256-square target (`bloom_build.ps`), then
// blurred across and down by a 15-tap Gaussian (`bloom_filter.ps`). Every target has 8 bits per channel, as in the
// engine, so each stage clamps to 1.

// The source, its sampler and the draw's `Bloom`. For the build, `z` is the threshold. For a filter, `xy` is one texel
// along its axis, and `z` is 1 to read only the side behind, as the extended engine's `bloom_filter.ps` does. The
// weights are `CalcGauss_wave`'s: taps 1 to 4, then 5 to 7 and the centre.
#import "generated/frame/bloom"

// `BLOOM_size_X` and `BLOOM_size_Y`.
const BLOOM_SIZE: vec2<f32> = vec2<f32>(256.0, 256.0);

// `bloom_build.ps`: returns twice the mean of the high part under a target texel, and the sum of its channels less the
// threshold.
//
// The engine reads four filtered taps, about a sixth of the footprint. The high part is jittered here, so those taps
// would hit or miss details smaller than a texel and flicker; the mean of the whole footprint does not.
@fragment
fn fs_bloom_build(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let size: vec2<f32> = vec2<f32>(textureDimensions(source));
  let texel: vec2<f32> = floor(in.clip.xy);
  let first: vec2<i32> = vec2<i32>(floor(texel * size / BLOOM_SIZE));
  let last: vec2<i32> = max(vec2<i32>(ceil((texel + 1.0) * size / BLOOM_SIZE)) - 1, first);
  var sum: vec3<f32> = vec3<f32>(0.0);

  for (var y: i32 = first.y; y <= last.y; y++) {
    for (var x: i32 = first.x; x <= last.x; x++) {
      sum += textureLoad(source, vec2<i32>(x, y), 0).rgb;
    }
  }

  let count: vec2<i32> = last - first + 1;
  let average: vec3<f32> = sum / f32(count.x * count.y) * 2.0;

  return vec4<f32>(average, dot(average, vec3<f32>(1.0)) - bloom.params.z);
}

// Returns the weight of tap `index`, from 1 to 7 out from the centre.
fn tap_weight(index: u32) -> f32 {
  if (index <= 4u) {
    return bloom.weights[0][index - 1u];
  }

  return bloom.weights[1][index - 5u];
}

// `bloom_filter.ps`: sums the centre and seven taps each way, each between two texels: 1.5, 3.5 ... 13.5 texels out.
@fragment
fn fs_bloom_filter(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let at: vec2<f32> = in.clip.xy / BLOOM_SIZE;
  let along: vec2<f32> = bloom.params.xy;
  let is_one_sided: bool = bloom.params.z > 0.5;
  var accumulated: vec4<f32> = bloom.weights[1].w * textureSampleLevel(source, source_sampler, at, 0.0);

  for (var index: u32 = 1u; index <= 7u; index++) {
    let offset: vec2<f32> = along * (2.0 * f32(index) - 0.5);
    let weight: f32 = tap_weight(index);

    accumulated += weight * textureSampleLevel(source, source_sampler, at - offset, 0.0);

    if (!is_one_sided) {
      accumulated += weight * textureSampleLevel(source, source_sampler, at + offset, 0.0);
    }
  }

  return accumulated;
}

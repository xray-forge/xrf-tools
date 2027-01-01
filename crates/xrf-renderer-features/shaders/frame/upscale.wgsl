#import "common/fullscreen"
#import "common/rcas"

// FidelityFX Super Resolution 1 (`ffx_fsr1.h`, MIT): EASU upscales a frame smaller than its viewport and RCAS sharpens
// the result. A third entry point downscales a frame resolved larger than its viewport.

// The source, which is the scene or the resolved frame for EASU and the downscale and the upscaled frame for RCAS; and
// `Upscale`, with the viewport's size in pixels and RCAS's `con`, `exp2(-stops)`, where 1 is the sharpest.
#import "generated/frame/upscale"

// Indices of EASU's twelve taps, by the names in `ffx_fsr1.h`.
const B: u32 = 0u;
const C: u32 = 1u;
const E: u32 = 2u;
const F: u32 = 3u;
const G: u32 = 4u;
const H: u32 = 5u;
const I: u32 = 6u;
const J: u32 = 7u;
const K: u32 = 8u;
const L: u32 = 9u;
const N: u32 = 10u;
const O: u32 = 11u;

// Returns a texel of the frame as it is stored, clamped to its edges.
fn load_stored(at: vec2<f32>, size: vec2<f32>) -> vec3<f32> {
  return textureLoad(source, vec2<i32>(clamp(at, vec2<f32>(0.0), size - 1.0)), 0).rgb;
}

// Returns a texel of the frame, clamped to its edges, in the range EASU and the downscale expect: linear light goes
// through the reversible tonemap.
fn load_clamped(at: vec2<f32>, size: vec2<f32>) -> vec3<f32> {
  let color: vec3<f32> = load_stored(at, size);

  return select(color, reversible_tonemap(color), upscale.linear > 0.5);
}

// Undoes the reversible tonemap of a linear frame's result.
fn stored(color: vec3<f32>) -> vec4<f32> {
  return vec4<f32>(select(color, reversible_tonemap_undone(color), upscale.linear > 0.5), 1.0);
}

// Returns twice the luma, in two multiply-adds.
fn luma2(color: vec3<f32>) -> f32 {
  return color.z * 0.5 + (color.x * 0.5 + color.y);
}

// One axis of `fsrEasuSetFloat`: the gradient, and its strength, zero where it reverses and 1 where it is steady,
// squared. The span is kept off zero, where HLSL's approximate reciprocal is finite and WGSL's is infinite.
fn easu_axis(before: f32, centre: f32, after: f32) -> vec2<f32> {
  let span: f32 = max(max(abs(after - centre), abs(centre - before)), 1e-8);
  let delta: f32 = after - before;
  let strength: f32 = saturate(abs(delta) / span);

  return vec2<f32>(delta, strength * strength);
}

// `fsrEasuSetFloat`: returns one bilinear corner's share of the edge's direction (`xy`) and strength (`z`) from the `+`
// of lumas around it.
fn easu_set(weight: f32, above: f32, left: f32, centre: f32, right: f32, below: f32) -> vec3<f32> {
  let x: vec2<f32> = easu_axis(left, centre, right);
  let y: vec2<f32> = easu_axis(above, centre, below);

  return vec3<f32>(x.x, y.x, x.y + y.y) * weight;
}

// `fsrEasuTapFloat`: returns a tap's weight, with its offset turned along the edge and stretched, by the approximate
// Lanczos-2 `(25/16 (2/5 x² - 1)² - 9/16) (w x² - 1)²` clipped at the window's end.
fn easu_tap(offset: vec2<f32>, direction: vec2<f32>, anisotropy: vec2<f32>, lobe: f32, clip: f32) -> f32 {
  let turned: vec2<f32> = vec2<f32>(
    offset.x * direction.x + offset.y * direction.y,
    -offset.x * direction.y + offset.y * direction.x,
  ) * anisotropy;
  let distance: f32 = min(dot(turned, turned), clip);
  let base: f32 = distance * (2.0 / 5.0) - 1.0;
  let window: f32 = lobe * distance - 1.0;

  return (base * base * (25.0 / 16.0) - (25.0 / 16.0 - 1.0)) * (window * window);
}

// `ffxFsrEasuFloat`: reconstructs each output pixel from the twelve drawn texels around it by an approximate Lanczos-2
// stretched along the local edge, clamped to the range of the four nearest.
@fragment
fn fs_easu(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let input_size: vec2<f32> = vec2<f32>(textureDimensions(source));
  let output_size: vec2<f32> = upscale.output_size;
  // Output pixel's centre in drawn pixels, less half a texel, so `f` is the texel at or left of it.
  let position: vec2<f32> = (floor(in.clip.xy) + 0.5) * (input_size / output_size) - 0.5;
  let base: vec2<f32> = floor(position);
  let fraction: vec2<f32> = position - base;
  // `b c` above, `e f g h` and `i j k l` across, `n o` below.
  var offsets: array<vec2<f32>, 12> = array<vec2<f32>, 12>(
    vec2<f32>(0.0, -1.0), vec2<f32>(1.0, -1.0),
    vec2<f32>(-1.0, 0.0), vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 0.0), vec2<f32>(2.0, 0.0),
    vec2<f32>(-1.0, 1.0), vec2<f32>(0.0, 1.0), vec2<f32>(1.0, 1.0), vec2<f32>(2.0, 1.0),
    vec2<f32>(0.0, 2.0), vec2<f32>(1.0, 2.0),
  );
  var colors: array<vec3<f32>, 12>;
  var lumas: array<f32, 12>;

  for (var index: u32 = 0u; index < 12u; index++) {
    colors[index] = load_clamped(base + offsets[index], input_size);
    lumas[index] = luma2(colors[index]);
  }

  let px: f32 = fraction.x;
  let py: f32 = fraction.y;
  let sums: vec3<f32> = easu_set((1.0 - px) * (1.0 - py), lumas[B], lumas[E], lumas[F], lumas[G], lumas[J])
    + easu_set(px * (1.0 - py), lumas[C], lumas[F], lumas[G], lumas[H], lumas[K])
    + easu_set((1.0 - px) * py, lumas[F], lumas[I], lumas[J], lumas[K], lumas[N])
    + easu_set(px * py, lumas[G], lumas[J], lumas[K], lumas[L], lumas[O]);

  // Normalize, taking a direction too short to trust as horizontal.
  let squared: f32 = dot(sums.xy, sums.xy);
  let is_flat: bool = squared < 1.0 / 32768.0;
  let direction: vec2<f32> = select(sums.xy * inverseSqrt(max(squared, 1e-12)), vec2<f32>(1.0, 0.0), is_flat);
  // From `0..2` to `0..1`, then squared.
  let edge: f32 = sums.z * 0.5;
  let shaped: f32 = edge * edge;
  // Stretch of the kernel, from 1 on an axis to `sqrt(2)` on a diagonal.
  let stretch: f32 = dot(direction, direction) / max(max(abs(direction.x), abs(direction.y)), 1e-8);
  let anisotropy: vec2<f32> = vec2<f32>(1.0 + (stretch - 1.0) * shaped, 1.0 - 0.5 * shaped);
  // The window grows from `sqrt(2)` to slightly over 2 with the edge.
  let lobe: f32 = 0.5 + (1.0 / 4.0 - 0.04 - 0.5) * shaped;
  let clip: f32 = 1.0 / lobe;
  let least: vec3<f32> = min(min(colors[F], colors[G]), min(colors[J], colors[K]));
  let most: vec3<f32> = max(max(colors[F], colors[G]), max(colors[J], colors[K]));
  var color: vec3<f32> = vec3<f32>(0.0);
  var weight: f32 = 0.0;

  for (var index: u32 = 0u; index < 12u; index++) {
    let tap: f32 = easu_tap(offsets[index] - fraction, direction, anisotropy, lobe, clip);

    color += colors[index] * tap;
    weight += tap;
  }

  return stored(min(most, max(least, color / weight)));
}

// `FsrRcasF`: sharpens each pixel by a lobe over its four neighbours, as `frame/present.wgsl` does where nothing is
// drawn over the image.
@fragment
fn fs_rcas(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let size: vec2<f32> = vec2<f32>(textureDimensions(source));
  let at: vec2<f32> = floor(in.clip.xy);
  let b: vec3<f32> = load_stored(at + vec2<f32>(0.0, -1.0), size);
  let d: vec3<f32> = load_stored(at + vec2<f32>(-1.0, 0.0), size);
  let e: vec3<f32> = load_stored(at, size);
  let f: vec3<f32> = load_stored(at + vec2<f32>(1.0, 0.0), size);
  let h: vec3<f32> = load_stored(at + vec2<f32>(0.0, 1.0), size);

  return vec4<f32>(rcas_sharpen_stored(b, d, e, f, h, upscale.sharpness, upscale.linear > 0.5), 1.0);
}

// Downscales by a box filter: each texel is weighted by the area the output pixel's footprint covers. The frame is at
// most twice the viewport on each side, so a footprint spans at most three texels on a side.
@fragment
fn fs_downsample(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let input_size: vec2<f32> = vec2<f32>(textureDimensions(source));
  let ratio: vec2<f32> = input_size / upscale.output_size;
  let start: vec2<f32> = floor(in.clip.xy) * ratio;
  let end: vec2<f32> = start + ratio;
  var sum: vec3<f32> = vec3<f32>(0.0);
  var weight: f32 = 0.0;

  for (var y: u32 = 0u; y < 3u; y++) {
    for (var x: u32 = 0u; x < 3u; x++) {
      let texel: vec2<f32> = floor(start) + vec2<f32>(f32(x), f32(y));
      let overlap: vec2<f32> = max(min(end, texel + 1.0) - max(start, texel), vec2<f32>(0.0));
      let share: f32 = overlap.x * overlap.y;

      if (share > 0.0) {
        sum += load_clamped(texel, input_size) * share;
        weight += share;
      }
    }
  }

  return stored(sum / max(weight, 1e-6));
}

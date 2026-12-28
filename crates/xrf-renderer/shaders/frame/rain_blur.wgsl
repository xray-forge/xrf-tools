#import "common/fullscreen"
#import "generated/frame/rain_blur"

// `ssfx_rain.ps` in two passes, on the temporal resolve's image at an eighth of its size, for the refractive drops to
// bend. Each texel first averages its whole 8x8 block, so the copy holds still as the camera moves. The blocks are then
// blurred as in Screen Space Shaders: the middle at weight 4 plus four diagonal taps two texels away, over 8. The image
// already holds the volumetric light, which its `volumetric_buffer` adds.

// Scene texels per texel of the copy, on each axis.
const SCALE: f32 = 8.0;

// Averages the scene's block under a texel of the copy with sixteen filtered reads, each between four texels.
@fragment
fn fs_rain_block(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let texel: vec2<f32> = 1.0 / vec2<f32>(textureDimensions(source));
  let at: vec2<f32> = in.clip.xy * SCALE * texel;
  var sum: vec3<f32> = vec3<f32>(0.0);

  for (var row: i32 = 0; row < 4; row++) {
    for (var column: i32 = 0; column < 4; column++) {
      let offset: vec2<f32> = (vec2<f32>(f32(column), f32(row)) * 2.0 - 3.0) * texel;

      sum += textureSampleLevel(source, source_sampler, at + offset, 0.0).rgb;
    }
  }

  return vec4<f32>(sum / 16.0, 1.0);
}

// Returns a texel of the copy, clamped to its edges.
fn block_at(texel: vec2<i32>) -> vec3<f32> {
  return textureLoad(source, clamp(texel, vec2<i32>(0), vec2<i32>(textureDimensions(source)) - 1), 0).rgb;
}

// Blurs the blocks, with each tap at a texel's centre.
@fragment
fn fs_rain_blur(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let at: vec2<i32> = vec2<i32>(in.clip.xy);
  var colour: vec3<f32> = block_at(at) * 4.0;

  colour += block_at(at + vec2<i32>(-2, 2)) + block_at(at + vec2<i32>(2, 2));
  colour += block_at(at + vec2<i32>(2, -2)) + block_at(at + vec2<i32>(-2, -2));

  return vec4<f32>(colour / 8.0, 1.0);
}

// Copies the displayed image into the refractive drops' own layer, so the temporal history never holds their streaks.
@fragment
fn fs_rain_copy(in: FullscreenVarying) -> @location(0) vec4<f32> {
  return textureLoad(source, vec2<i32>(in.clip.xy), 0);
}

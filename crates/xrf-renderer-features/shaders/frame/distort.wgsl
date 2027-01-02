#import "common/camera"
#import "common/fullscreen"
#import "common/lighting"

// Distortion: the frame read at an offset of `(distort.xy - 0.5) * strength`, then mixed towards the bloom by
// `distort.z`, for hot haze and wavy glass.
//
// It runs at the drawn size before the temporal resolve; after it, the jittered depth and mask would make the edges of
// haze flicker with nothing to smooth them. An offset that would read something nearer than the texel reads the texel
// itself, so water does not copy a railing standing in it.

// The undistorted frame, the distortion target, the G-buffer's depth, the separable bloom and its sampler, and the
// strength and blur switch.
#import "generated/frame/distort"

// Value of the distortion target where nothing distorts.
const NEUTRAL_DISTORTION: f32 = 127.0 / 255.0;

// Allowance for reading something nearer than the texel: in metres, and as a share of the texel's distance.
const NEARER_MARGIN: f32 = 0.25;
const NEARER_SHARE: f32 = 0.02;

// Returns a texel's distance along the view in metres, or a very large one where nothing is drawn.
fn view_distance(texel: vec2<i32>) -> f32 {
  let stored: f32 = textureLoad(depth_target, texel, 0);

  return select(-camera_view_position(vec2<f32>(texel) + 0.5, stored).z, 1e6, stored <= 0.0);
}

@fragment
fn fs_distort(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let texel: vec2<i32> = vec2<i32>(in.clip.xy);
  let size: vec2<f32> = camera.viewport.xy;
  let distorted: vec4<f32> = textureLoad(distortion, texel, 0);
  let offset: vec2<f32> = (distorted.xy - NEUTRAL_DISTORTION) * distort.strength;
  var read: vec2<i32> = texel;

  // A texel with no offset reads itself and needs no depth test.
  if (any(offset != vec2<f32>(0.0))) {
    let moved: vec2<i32> = vec2<i32>(clamp(vec2<f32>(texel) + offset * size, vec2<f32>(0.0), size - 1.0));
    let here: f32 = view_distance(texel);

    if (view_distance(moved) >= here - max(NEARER_MARGIN, here * NEARER_SHARE)) {
      read = moved;
    }
  }

  let color: vec4<f32> = textureLoad(frame, read, 0);

  // Mixes in the separable bloom at the same screen position, where a bloom is drawn.
  if (distort.is_blurred == 0u || distorted.z <= 0.0) {
    return color;
  }

  let bloom: vec3<f32> = textureSampleLevel(bloom_target, bloom_sampler, (vec2<f32>(texel) + 0.5) / size, 0.0).rgb;

  return vec4<f32>(mix(color.rgb, bloom * HIGH_RANGE, distorted.z), color.a);
}

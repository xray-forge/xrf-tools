#import "common/lighting"
#import "common/sky"
#import "common/fullscreen"
#import "common/math"

// Blurs the drawn sky, both skies and their clouds, into the haze map that the distance fades into. A texel is a
// direction, bearing across and height up, averaged over a flat ellipse.

#import "generated/frame/sky_haze"

// Size of the map in texels, bearings by heights, as `frame/targets/view_targets.rs` allocates it.
const HAZE_SIZE: vec2<f32> = vec2<f32>(64.0, 32.0);

// Taps per ring, and the rings' radii as shares of the blur's reach.
const RING_TAPS: i32 = 8;
const RINGS: array<f32, 3> = array<f32, 3>(0.33, 0.66, 1.0);

// Half angles of the blur: wide across, so no cloud's shape survives, and small up and down, so the sky's own gradient
// stays and the horizon does not read the darker rim below it.
const ACROSS: f32 = 15.0 * PI / 180.0;
const UP: f32 = 3.0 * PI / 180.0;

// Returns the drawn sky along a direction lifted above the fold, since the box's rim below it is not part of the haze.
fn sample_sky(direction: vec3<f32>, scale: f32) -> vec3<f32> {
  let lifted: vec3<f32> = normalize(vec3<f32>(direction.x, max(direction.y, length(direction.xz) * HAZE_TOP), direction.z));

  return sky_shown(lighting, lifted, scale);
}

@fragment
fn fs_sky_haze(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let uv: vec2<f32> = in.clip.xy / HAZE_SIZE;
  let scale: f32 = picture_exposure(lighting, exposure);
  let bearing: f32 = (uv.x - 0.5) * PI * 2.0;
  // Matches `sky_haze_coordinates`: the height runs up from the nadir.
  let height: f32 = (uv.y - 0.5) * PI;
  let direction: vec3<f32> = vec3<f32>(cos(height) * sin(bearing), sin(height), cos(height) * cos(bearing));
  // Axes around the direction; at the poles, where it is vertical, any will do.
  let side: vec3<f32> = normalize(vec3<f32>(direction.z, 0.0, -direction.x) + vec3<f32>(1e-4, 0.0, 0.0));
  let up: vec3<f32> = normalize(cross(direction, side));
  var sum: vec3<f32> = sample_sky(direction, scale);
  var taps: f32 = 1.0;
  var rings: array<f32, 3> = RINGS;

  for (var ring: i32 = 0; ring < 3; ring++) {
    let reach: f32 = rings[ring];
    let across: f32 = tan(ACROSS * reach);
    let upward: f32 = tan(UP * reach);

    for (var tap: i32 = 0; tap < RING_TAPS; tap++) {
      let angle: f32 = (f32(tap) + reach) / f32(RING_TAPS) * PI * 2.0;
      let turned: vec3<f32> = normalize(direction + side * cos(angle) * across + up * sin(angle) * upward);

      sum += sample_sky(turned, scale);
      taps += 1.0;
    }
  }

  return vec4<f32>(sum / taps, 1.0);
}

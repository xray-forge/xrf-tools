#import "common/camera"
#import "common/fullscreen"

// Writes the sky's motion as the camera turns to the motion target where nothing is drawn. Resolves that read the whole
// target, DLSS's above all, would otherwise hold the sky still on the screen and drag its history along.

// The frame's depth.
#import "generated/frame/sky_motion"

// Metres to a pixel's sky point, far enough that the camera's own travel does not visibly move it.
const SKY_DISTANCE: f32 = 1e5;

@fragment
fn fs_sky_motion(in: FullscreenVarying) -> @location(0) vec2<f32> {
  if (textureLoad(depth_target, vec2<i32>(in.clip.xy), 0) > 0.0) {
    discard;
  }

  let toward: vec3<f32> = normalize(camera_view_position(in.clip.xy, 1.0));
  let sky: vec3<f32> = camera.position.xyz + (transpose(camera.view) * vec4<f32>(toward, 0.0)).xyz * SKY_DISTANCE;

  return camera_motion(sky, sky);
}

#import "common/camera"
#import "common/scene_light"
#import "common/fullscreen"
#import "common/lighting"
#import "common/debanding"

// Scattering of the height fog over the finished scene, before its bloom. The shown scene is blurred to a quarter of
// its size, blurred again to half, then debanded and laid over the scene where it is brighter, weighted by the height
// fog squared and by the similarity of the two, so a lit window does not glow into the dark fog around it. The fog's
// own colour is already in the scene.

// A stage's source, the previous stage's blur, their sampler, the depth, the lighting, and the target size, strength
// and clock.
#import "generated/frame/fog_scattering"

// Rotation between successive reads of the blur's spiral.
const SPIRAL_TURN: mat2x2<f32> = mat2x2<f32>(-0.666276, -0.745705, 0.745705, -0.666276);
// Reads of the blur.
const SPIRAL_READS: i32 = 12;
// Debanding passes of the blur, and their largest radius in frame pixels.
const SCATTER_DEBAND_PASSES: u32 = 2u;
const SCATTER_DEBAND_RADIUS: f32 = 48.0;

// Start of the spiral at every pixel: interleaved gradient noise at a texel's centre, times a quarter turn.
const SPIRAL_START: f32 = 1.4640113;

// Averages twelve reads of the source on a spiral out from the pixel, in target texels. The first stage reads the scene
// as it is shown.
@fragment
fn fs_scatter_blur(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let size: vec2<f32> = scattering.size;
  let uv: vec2<f32> = in.clip.xy / size;
  let pixel: vec2<f32> = 1.0 / size;
  var offset: vec2<f32> = vec2<f32>(SPIRAL_START);
  var reach: f32 = 0.9;
  var sum: vec3<f32> = vec3<f32>(0.0);

  for (var index: i32 = 0; index < SPIRAL_READS; index++) {
    reach += 1.0 / reach;
    offset = offset * SPIRAL_TURN;
    let read: vec3<f32> = textureSampleLevel(source, source_sampler, uv + offset * (reach - 1.0) * pixel, 0.0).rgb;

    sum += select(read, scene_shown(read), scattering.is_reading_scene != 0u);
  }

  return vec4<f32>(sum / f32(SPIRAL_READS), 1.0);
}

// Mixes the scene towards the brighter of itself and the half-size blur, weighted by the fog squared and the similarity
// squared, from a tenth up. The mix is done in the scene's own light, so a pixel without scattering keeps its value,
// highlights past the shown range included.
@fragment
fn fs_scattering(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let texel: vec2<i32> = vec2<i32>(in.clip.xy);
  let held: vec3<f32> = textureLoad(source, texel, 0).rgb;
  let image: vec3<f32> = scene_shown(held);
  let depth: f32 = textureLoad(depth_target, texel, 0);

  // The engine measures no fog where nothing is drawn.
  if (depth <= 0.0) {
    return vec4<f32>(held, 1.0);
  }

  let position: vec3<f32> = camera_view_position(in.clip.xy, depth);
  let height: f32 = camera.position.y + (transpose(camera.view) * vec4<f32>(position, 0.0)).y;
  let fog: f32 = fog_amount_at(lighting, position, height);
  let uv: vec2<f32> = in.clip.xy / scattering.size;
  let read: vec3<f32> = textureSampleLevel(blurred, source_sampler, uv, 0.0).rgb;
  let blur: vec3<f32> = debanded(blurred, source_sampler, read, uv, 1.0 / scattering.size, SCATTER_DEBAND_PASSES,
    SCATTER_DEBAND_RADIUS, scattering.time, DISPLAY_UNGRADED);
  let alike: f32 = dot(blur, saturate(image));
  let share: f32 = fog * fog * alike * alike;
  let weight: f32 = smoothstep(0.1, 1.0 - scattering.intensity * 0.8, share);

  return vec4<f32>(mix(held, scene_from_shown(max(image, blur)), weight), 1.0);
}

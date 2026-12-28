#import "common/camera"
#import "common/scene_light"
#import "common/lighting"
#import "common/fullscreen"
#import "common/froxel"

// Adds the light the froxels scatter up to each pixel's depth to the frame, as `combine_volumetric` adds the engine's
// shafts, and writes the frame (`scene_before`) with it into another target. At the authored levels it is added to the
// frame's display values, as in the engine (`fs_volumetric_composite_display`).

#import "generated/frame/volumetric_composite"

// Scene with the light added, tonemapped, and the light to add to its high part, as in `combine_volumetric.ps`.
struct CompositeOutput {
  @location(0) low: vec4<f32>,
  @location(1) high: vec4<f32>,
};

// Returns what the froxels scatter up to a pixel's depth: light, or at the authored levels the engine's display values,
// which `froxel_inject` gathers there.
fn scattered(pixel: vec2<f32>) -> vec3<f32> {
  let depth: f32 = textureLoad(depth_target, vec2<i32>(pixel), 0);
  // Distance along the view, far off for the sky.
  let distance: f32 = select(1e6, -camera_view_position(pixel, max(depth, 1e-7)).z, depth > 0.0);
  let screen: vec2<f32> = pixel / camera.viewport.xy;
  // A froxel holds the light gathered up to its slice's far edge, so a depth reads half a slice nearer.
  let along: f32 = froxel_share(froxels, distance) - 0.5 / froxels.size.z;

  return textureSampleLevel(froxel_integrated, froxel_sampler, vec3<f32>(screen, along), 0.0).rgb;
}

// Returns the frame at a pixel, `before`, with `light` added, and the light's high part.
fn composite(before: vec4<f32>, light: vec3<f32>, scale: f32) -> CompositeOutput {
  return CompositeOutput(
    vec4<f32>(before.rgb + scene_from_light(light, scale), before.a),
    vec4<f32>(tonemap_high(light, scale), 0.0),
  );
}

@fragment
fn fs_volumetric_composite_light(in: FullscreenVarying) -> CompositeOutput {
  let before: vec4<f32> = textureLoad(scene_before, vec2<i32>(in.clip.xy), 0);

  return composite(before, scattered(in.clip.xy), frame_scale(lighting, exposure));
}

// Composite at the authored levels. The engine adds its shafts to the combined image's display values
// (`combine_volumetric`) and the display decodes the sum, so each channel rises by `(d + s)^2.2 - d^2.2`. `d` is the
// frame's display value in the engine's units, clamped to the tonemap's white like the engine's 8-bit image, and `s` is
// the froxels' in the lights' authored colours. Decoded alone and added as light, they would lift a low sun's shade a
// thirtieth as far.
@fragment
fn fs_volumetric_composite_display(in: FullscreenVarying) -> CompositeOutput {
  let before: vec4<f32> = textureLoad(scene_before, vec2<i32>(in.clip.xy), 0);
  let added: vec3<f32> = scattered(in.clip.xy);
  let scale: f32 = frame_scale(lighting, exposure);
  let unit: f32 = scale * light_scale(lighting);
  let shown: vec3<f32> = min(srgb_encoded(max(before.rgb, vec3<f32>(0.0)) / unit), vec3<f32>(1.0));
  let light: vec3<f32> = (srgb_decoded(shown + added) - srgb_decoded(shown)) * light_scale(lighting);

  return composite(before, light, scale);
}

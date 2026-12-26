#import "common/camera"
#import "common/display_transform"
#import "common/fullscreen"
#import "common/hmodel"
#import "common/lighting"
#import "common/scene_light"

// Conversions of a linear scene to display values and back. The engine blends its surfaces and effects in the frame it
// shows, so what draws between the two blends by its painted opacity over any ground, one layer over another.

// The targets read, the lighting and the exposure.
#import "generated/frame/display_blend"

struct ShownVarying {
  @builtin(position) clip: vec4<f32>,
  // How bright one layer may show (`brightest_layer`), the same over the frame.
  @location(0) @interpolate(flat) brightest: f32,
};

// Returns the largest channel of a colour.
fn peak(colour: vec3<f32>) -> f32 {
  return max(colour.r, max(colour.g, colour.b));
}

// Returns the brightest one layer may show: painted white, or white matter lit by the open sky and sun.
fn brightest_layer() -> f32 {
  let painted: f32 = peak(picture_for_display(vec3<f32>(1.0), lighting.display));

  if (!is_light_linear()) {
    return painted;
  }

  return max(painted, peak(shown_from_light(unfacing_light(lighting, 1.0), frame_scale(lighting, exposure))));
}

@vertex
fn vs_shown(@builtin(vertex_index) index: u32) -> ShownVarying {
  return ShownVarying(fullscreen_corner(index), brightest_layer());
}

// Writes the shown colour of the scene. Alpha, which no layer changes, holds how bright they may leave the texel.
@fragment
fn fs_shown(in: ShownVarying) -> @location(0) vec4<f32> {
  let shown: vec3<f32> = scene_shown(textureLoad(source, vec2<i32>(in.clip.xy), 0).rgb);

  return vec4<f32>(shown, max(peak(shown), in.brightest));
}

// Writes a shown colour back into the scene. Layers added one over another stop at the brightness in alpha, as they
// stop at white in the engine's eight-bit frame.
@fragment
fn fs_scene(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let shown: vec4<f32> = textureLoad(source, vec2<i32>(in.clip.xy), 0);

  return vec4<f32>(scene_from_shown(min(shown.rgb, vec3<f32>(shown.a))), 1.0);
}

// Writes the scene under a layer of display values, blended as the layer's colour is painted. The layer holds its
// colour times its cover, with the cover in alpha. The scene stays as it is where nothing covers it.
@fragment
fn fs_laid(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let texel: vec2<i32> = vec2<i32>(in.clip.xy);
  let scene: vec4<f32> = textureLoad(source, texel, 0);
  let over: vec4<f32> = textureLoad(layer, texel, 0);

  if (over.a <= 0.0) {
    return scene;
  }

  return vec4<f32>(scene_from_shown(over.rgb + scene_shown(scene.rgb) * (1.0 - over.a)), scene.a);
}

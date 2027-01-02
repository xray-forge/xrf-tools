#import "common/camera"
#import "common/display_transform"
#import "common/image_based_lighting"
#import "common/lighting"
#import "common/scene_light"

// Lays layers of display values over a linear scene, in place. Surfaces and effects are authored to blend in the shown
// frame, so what draws in a layer blends by its painted opacity over any ground, one surface over another.
//
// A layer starts clear and holds its colour times its cover, with the cover in alpha. An added surface leaves the cover
// as it is, so a texel drawn in may hold colour without cover.

// The scene, the layer, the lighting and the exposure.
#import "generated/frame/display_blend"

// Pixels a workgroup takes a side (`DisplayBlendPass::WORKGROUP`).
const WORKGROUP: u32 = 8u;

// Pixels a dispatch takes, from its first to before `end`, in a struct because the HLSL backend takes immediates only
// as one.
struct LayerArea {
  first: vec2<u32>,
  end: vec2<u32>,
};

var<immediate> area: LayerArea;

// How bright a surface of the layer may show (`brightest_surface`), found once a workgroup.
var<workgroup> brightest: f32;

// Returns the largest channel of a colour.
fn peak(colour: vec3<f32>) -> f32 {
  return max(colour.r, max(colour.g, colour.b));
}

// Returns the brightest one surface of a layer may show: painted white, or white matter lit by the open sky and sun.
fn brightest_surface() -> f32 {
  let painted: f32 = peak(picture_for_display(vec3<f32>(1.0), lighting.display));

  if (!is_light_linear()) {
    return painted;
  }

  return max(painted, peak(shown_from_light(unfacing_light(lighting, 1.0), frame_scale(lighting, exposure))));
}

// Writes the scene under the layer where anything was drawn in it. Surfaces added one over another stop at the
// brightest a surface or the scene behind them may show, as they stop at white in an eight-bit frame.
@compute @workgroup_size(WORKGROUP, WORKGROUP)
fn cs_lay_over_scene(@builtin(global_invocation_id) id: vec3<u32>, @builtin(local_invocation_index) index: u32) {
  if (index == 0u) {
    brightest = brightest_surface();
  }

  workgroupBarrier();

  let texel: vec2<u32> = area.first + id.xy;

  if (any(texel >= area.end)) {
    return;
  }

  let over: vec4<f32> = textureLoad(layer, texel, 0);

  if (all(over == vec4<f32>(0.0))) {
    return;
  }

  let under: vec4<f32> = textureLoad(scene, texel);
  let shown: vec3<f32> = scene_shown(under.rgb);
  let laid: vec3<f32> = min(over.rgb + shown * (1.0 - over.a), vec3<f32>(max(peak(shown), brightest)));

  textureStore(scene, texel, vec4<f32>(scene_from_shown(laid), under.a));
}

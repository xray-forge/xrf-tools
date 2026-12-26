#import "common/camera"
#import "common/octahedral"
#import "common/fullscreen"
#import "common/wet"

// `rain_apply_normal` and `rain_apply_gloss` in one pass: writes back the normal the patch bent, darkens the albedo and
// raises the gloss by the wetness, wherever anything is drawn.

// The depth, the material flags, the patch, the wet surface and the settings. The patch borrows the light target before
// any light is drawn: the packed normal in `xy`, the gloss added in `z`, and the engine's wetness in `w`. The wet
// surface of the puddled wetting holds the share of a puddle in `g` and its water's depth in metres in `b`.
#import "generated/frame/wet_apply"

// Returns whether anything is drawn at a pixel.
fn is_drawn(texel: vec2<i32>) -> bool {
  return textureLoad(depth_target, texel, 0) > 0.0;
}

// The normal to write back, and the factor on the albedo with the gloss to add in alpha, applied by the albedo target's
// blend.
struct WetLook {
  @location(0) normal: vec2<f32>,
  @location(1) albedo: vec4<f32>,
};

// Returns the engine's factor on the albedo for a wetness, darker the wetter. The extended engine adds half the level's
// wetness, which brightens what is least wet.
fn wet_darkening(gloss: f32) -> f32 {
  let darker: f32 = 1.0 - sqrt(gloss);

  return select(max(darker, 0.5), darker + wet.puddles.x * 0.5, wet.is_extended > 0.5);
}

// Writes the engine's wet look: the bent normal, the albedo's factor and the patch's added gloss.
@fragment
fn fs_wet_apply(in: FullscreenVarying) -> WetLook {
  let texel: vec2<i32> = vec2<i32>(in.clip.xy);

  if (!is_drawn(texel)) {
    discard;
  }

  let wetted: vec4<f32> = textureLoad(patched, texel, 0);

  return WetLook(wetted.xy, vec4<f32>(vec3<f32>(wet_darkening(wetted.w)), wetted.z));
}

// Look of a puddle: the factor on the soaked floor's albedo, the absorption of its muddy water per metre, strongest in
// blue, and the share of the ground's own colour that silt scatters back in the floor's place. A shallow puddle reads
// as a dark neutral grey, neither brown nor black.
const PUDDLE_TINT: vec3<f32> = vec3<f32>(0.32, 0.31, 0.3);
const PUDDLE_ABSORPTION: vec3<f32> = vec3<f32>(1.5, 2.2, 3.5);
const PUDDLE_SILT: vec3<f32> = vec3<f32>(0.45, 0.42, 0.38);

// Writes the puddled wet look: the bent normal, the albedo's factor for a wet surface or, under a puddle, for its floor
// seen through the water, and the patch's added gloss.
@fragment
fn fs_wet_apply_puddled(in: FullscreenVarying) -> WetLook {
  let texel: vec2<i32> = vec2<i32>(in.clip.xy);

  if (!is_drawn(texel)) {
    discard;
  }

  let wetted: vec4<f32> = textureLoad(patched, texel, 0);
  let surface: vec4<f32> = textureLoad(wet_surface, texel, 0);
  // Light that reaches the floor and returns, with the silt's share in place of the rest.
  let through: vec3<f32> = exp(-PUDDLE_ABSORPTION * 2.0 * surface.b);
  let water: vec3<f32> = mix(PUDDLE_SILT, PUDDLE_TINT * through, through);

  return WetLook(wetted.xy, vec4<f32>(mix(vec3<f32>(wet_darkening(wetted.w)), water, surface.g), wetted.z));
}

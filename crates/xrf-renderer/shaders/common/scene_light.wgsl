// Conversions between light, shown colours and the scene target.
//
// The scene holds tonemapped colour, as the engine's passes draw it, or linear light at the frame's exposure, which the
// window pass tonemaps once (`camera.output.x`). Under linear lighting (`camera.output.w`) every colour authored as a
// display value is decoded before it is lit (`authored_colour`), except that the weather's lights and the lamps keep
// their strength and only their hue is decoded (`srgb_light`). The window pass then encodes the tonemapped frame for
// the display.

#import "common/camera"
#import "common/lighting"
#import "common/srgb"

fn is_scene_linear() -> bool {
  return camera.output.x > 0.5;
}

fn is_light_linear() -> bool {
  return camera.output.w > 0.5;
}

// Returns whether the lamps fall off by the windowed inverse square (`light_share`). They do at the anchored and
// physical levels; the authored levels keep the engine's falloff.
fn is_falloff_inverse_square() -> bool {
  return camera.output.w > 1.5;
}

// Returns a colour authored as a display value, such as a texture's or the fog's, as the frame lights with it: decoded
// from sRGB under linear lighting, unchanged under the engine's.
fn authored_colour(colour: vec3<f32>) -> vec3<f32> {
  if (is_light_linear()) {
    return srgb_decoded(colour);
  }

  return colour;
}

// Returns an amount of light tuned as a display value, such as a falloff or a scattering density, as a share of light.
// It is decoded under linear lighting, so a decoded light times it gives the light the engine's display value showed.
fn authored_amount(amount: f32) -> f32 {
  if (is_light_linear()) {
    return srgb_decoded(vec3<f32>(amount)).x;
  }

  return amount;
}

// Shown brightness of the land as a share of the smoke or rain before it, for a pass that cannot read the land.
const LAND_SHARE: f32 = 0.5;

// Returns the opacity of a colour painted to blend as a display value, converted under linear lighting
// (`linear_opacity`). `behind` is the shown brightness of what lies behind as a share of the colour's.
fn authored_opacity(opacity: f32, behind: f32) -> f32 {
  if (is_light_linear()) {
    return linear_opacity(opacity, behind);
  }

  return opacity;
}

// Returns light at `scale` as the scene holds it: tonemapped, or linear at its exposure.
fn scene_from_light(light: vec3<f32>, scale: f32) -> vec3<f32> {
  return select(tonemap(light, scale), light * scale, is_scene_linear());
}

// Returns light at `scale` as its shown colour, which `scene_from_shown` takes back: tonemapped, and encoded for the
// display under linear lighting.
fn shown_from_light(light: vec3<f32>, scale: f32) -> vec3<f32> {
  let tonemapped: vec3<f32> = tonemap(light, scale);

  return select(tonemapped, srgb_encoded(tonemapped), is_light_linear());
}

// Returns a colour the engine draws as shown (the sky, a sprite, the water) as the scene holds it. In a linear scene
// that is the light at an exposure of one that the window pass shows as this colour.
fn scene_from_shown(shown: vec3<f32>) -> vec3<f32> {
  return select(shown, untonemapped(authored_colour(shown), 1.0), is_scene_linear());
}

// Returns the shown colour of what the scene holds.
fn scene_shown(held: vec3<f32>) -> vec3<f32> {
  let tonemapped: vec3<f32> = tonemap(held, 1.0);

  return select(held, select(tonemapped, srgb_encoded(tonemapped), is_light_linear()), is_scene_linear());
}

// Returns the light, at `scale`, of what the scene holds.
fn scene_light(held: vec3<f32>, scale: f32) -> vec3<f32> {
  return select(untonemapped(held, scale), held / max(scale, 1e-4), is_scene_linear());
}

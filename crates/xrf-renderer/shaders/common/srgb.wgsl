// Transfer of the sRGB display that the engine's colours were authored on: the 2.2 power of the standard's reference
// display (IEC 61966-2-1), not the piecewise curve of its encoding.
//
// The game multiplies its colours as display values, and a power gives every such product back unchanged. The piecewise
// curve's linear toe would make the weak channel of a dark product several times too dark.

// Power of the reference display.
const SRGB_DISPLAY_POWER: f32 = 2.2;

// Returns encoded values as linear light.
fn srgb_decoded(color: vec3<f32>) -> vec3<f32> {
  return pow(max(color, vec3<f32>(0.0)), vec3<f32>(SRGB_DISPLAY_POWER));
}

// Returns a weather light authored as a display value (sun, ambient, hemisphere colour) as linear light, with its hue
// decoded and its luminance kept.
//
// The game balances these lights by their display values, and decoding them whole would raise every ratio between two
// of them to the transfer's power. Unity's `lightsUseLinearIntensity` keeps a light's intensity the same way. The
// result is proportional to the input, so a gain can be applied before or after.
fn srgb_light(colour: vec3<f32>) -> vec3<f32> {
  let luminance_weights: vec3<f32> = vec3<f32>(0.2126, 0.7152, 0.0722);
  let peak: f32 = max(max(colour.r, colour.g), colour.b);

  if (peak <= 0.0) {
    return vec3<f32>(0.0);
  }

  let hue: vec3<f32> = srgb_decoded(max(colour, vec3<f32>(0.0)) / peak);

  return hue * (dot(colour, luminance_weights) / max(dot(hue, luminance_weights), 1e-12));
}

// Returns the display value a light of `srgb_light` was authored as: its hue encoded, its luminance kept.
fn srgb_light_authored(light: vec3<f32>) -> vec3<f32> {
  let luminance_weights: vec3<f32> = vec3<f32>(0.2126, 0.7152, 0.0722);
  let peak: f32 = max(max(light.r, light.g), light.b);

  if (peak <= 0.0) {
    return vec3<f32>(0.0);
  }

  let hue: vec3<f32> = pow(max(light, vec3<f32>(0.0)) / peak, vec3<f32>(1.0 / SRGB_DISPLAY_POWER));

  return hue * (dot(light, luminance_weights) / max(dot(hue, luminance_weights), 1e-12));
}

// Returns linear light encoded for an sRGB display.
fn srgb_encoded(color: vec3<f32>) -> vec3<f32> {
  return pow(max(color, vec3<f32>(0.0)), vec3<f32>(1.0 / SRGB_DISPLAY_POWER));
}

// Returns the opacity that blends a colour in linear light as `opacity` blends display values, which painted opacities
// are tuned for. Unconverted, a faint grey over a dark land shows about twice as strong.
//
// `behind` is the shown brightness of what lies behind as a share of the colour's. The conversion is exact there.
fn linear_opacity(opacity: f32, behind: f32) -> f32 {
  let land: f32 = pow(behind, SRGB_DISPLAY_POWER);

  // Both blends agree on a background as bright as the colour.
  if (abs(1.0 - land) < 1e-2) {
    return opacity;
  }

  return (pow(mix(behind, 1.0, opacity), SRGB_DISPLAY_POWER) - land) / (1.0 - land);
}

// Returns the linear light that a light authored as a display value adds over the lights `under` it: per channel, the
// decode of their sum less the decode of `under`, as `anchored_light` on the CPU.
fn anchored_light(light: vec3<f32>, under: vec3<f32>) -> vec3<f32> {
  let below: vec3<f32> = max(under, vec3<f32>(0.0));

  return max(srgb_decoded(max(light, vec3<f32>(0.0)) + below) - srgb_decoded(below), vec3<f32>(0.0));
}

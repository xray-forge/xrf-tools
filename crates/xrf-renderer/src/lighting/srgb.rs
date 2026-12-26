use xrf_math::glam::Vec3;
// The display's transfer, the same as `srgb_decoded` and its inverse in `common/srgb.wgsl`, shared with the texture
// tools.
pub(crate) use xrf_math::{SRGB_DISPLAY_POWER, srgb_decoded, srgb_encoded};
use xrf_renderer_contract::luminance;

/// Returns a colour authored as a display value, such as a lamp's or a picture's, as light (`authored_colour` in
/// `common/scene_light.wgsl`).
///
/// It is decoded under linear lighting and unchanged under the engine's.
pub(crate) fn authored_colour(colour: Vec3, is_linear: bool) -> Vec3 {
  if is_linear {
    Vec3::new(srgb_decoded(colour.x), srgb_decoded(colour.y), srgb_decoded(colour.z))
  } else {
    colour
  }
}

/// Returns one of the weather's lights authored as a display value (sun, ambient, hemisphere) as light (`srgb_light` in
/// `common/srgb.wgsl`).
///
/// Under linear lighting the hue is decoded and the luminance kept, since the game balances these lights by their
/// display values. Under the engine's lighting it is unchanged.
pub(crate) fn authored_light(colour: Vec3, is_linear: bool) -> Vec3 {
  let peak: f32 = colour.max_element();

  if !is_linear || peak <= 0.0 {
    return if is_linear { Vec3::ZERO } else { colour };
  }

  let hue: Vec3 = authored_colour(colour.max(Vec3::ZERO) / peak, true);

  hue * (luminance(colour) / luminance(hue).max(1e-12))
}

/// Returns the linear light, in the engine's units, that a light authored as a display value adds over the lights
/// `under` it.
///
/// For each channel it is the decoded sum less the decoded `under`. Lights anchored over each other in turn add up to
/// the decode of the engine's sum where all of them shine, and add linearly where only some do.
pub(crate) fn anchored_light(light: Vec3, under: Vec3) -> Vec3 {
  let under: Vec3 = under.max(Vec3::ZERO);

  (authored_colour(light.max(Vec3::ZERO) + under, true) - authored_colour(under, true)).max(Vec3::ZERO)
}

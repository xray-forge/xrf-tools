//! CPU versions of the display transforms as published: Khronos PBR Neutral's reference (its shoulder only), three.js's
//! AgX, and the extended Reinhard curve on display-encoded light, all from linear light to linear display colour.
//!
//! `common/display_transform.wgsl` runs them on the GPU, and a GPU test compares the two.
//! `DisplayMode::get_anchor_stops` solves its anchors from them.

use xrf_math::glam::{Mat3, Vec3};
use xrf_renderer_contract::luminance;
use xrf_renderer_scene::{srgb_decoded, srgb_encoded};

/// White point of the extended Reinhard curve.
const WHITE: f32 = 1.7;
/// Luminance that the grading's contrast pivots on, as in `graded`.
const MIDDLE_GREY: f32 = 0.18;

/// Applies the extended Reinhard curve per channel, `x (1 + x / W²) / (1 + x)`.
fn extended_reinhard_curve(light: Vec3) -> Vec3 {
  light * (Vec3::ONE + light / (WHITE * WHITE)) / (Vec3::ONE + light)
}

/// Applies the extended Reinhard curve to display-encoded light, and returns the display's linear colour.
pub(crate) fn extended_reinhard(light: Vec3) -> Vec3 {
  let encoded: Vec3 = light.to_array().map(srgb_encoded).into();

  extended_reinhard_curve(encoded).to_array().map(srgb_decoded).into()
}

/// Applies the shoulder of Khronos PBR Neutral, from the reference GLSL of its specification, without the toe.
///
/// Colours below the shoulder's start are unchanged.
pub(crate) fn pbr_neutral(colour: Vec3) -> Vec3 {
  let start: f32 = 0.8 - 0.04;
  let desaturation: f32 = 0.15;
  let peak: f32 = colour.max_element();

  if peak < start {
    return colour.clamp(Vec3::ZERO, Vec3::ONE);
  }

  let d: f32 = 1.0 - start;
  let compressed: f32 = 1.0 - d * d / (peak + d - start);
  let grey: f32 = 1.0 - 1.0 / (desaturation * (peak - compressed) + 1.0);

  (colour * (compressed / peak))
    .lerp(Vec3::splat(compressed), grey)
    .clamp(Vec3::ZERO, Vec3::ONE)
}

/// Applies AgX's base look as in three.js's `AgXToneMapping`: Rec. 2020, the inset, a log encoding from −12.47 to +4.03
/// stops, the polynomial sigmoid, the outset, the 2.2 power, and back to sRGB.
pub(crate) fn agx(colour: Vec3) -> Vec3 {
  let to_rec2020: Mat3 = Mat3::from_cols(
    Vec3::new(0.6274, 0.0691, 0.0164),
    Vec3::new(0.3293, 0.9195, 0.0880),
    Vec3::new(0.0433, 0.0113, 0.8956),
  );
  let from_rec2020: Mat3 = Mat3::from_cols(
    Vec3::new(1.6605, -0.1246, -0.0182),
    Vec3::new(-0.5876, 1.1329, -0.1006),
    Vec3::new(-0.0728, -0.0083, 1.1187),
  );
  let inset: Mat3 = Mat3::from_cols(
    Vec3::new(0.85662715, 0.13731897, 0.11189821),
    Vec3::new(0.09512124, 0.761242, 0.07679942),
    Vec3::new(0.048251606, 0.10143904, 0.81130237),
  );
  let outset: Mat3 = Mat3::from_cols(
    Vec3::new(1.1271006, -0.14132976, -0.14132976),
    Vec3::new(-0.11060664, 1.1578237, -0.11060664),
    Vec3::new(-0.016493939, -0.016493939, 1.2519364),
  );
  let (least, most): (f32, f32) = (-12.47393, 4.026069);
  let encoded: Vec3 = (inset * (to_rec2020 * colour))
    .max(Vec3::splat(1e-10))
    .to_array()
    .map(|channel| ((channel.log2() - least) / (most - least)).clamp(0.0, 1.0))
    .into();
  let sigmoid = |x: f32| {
    let x2: f32 = x * x;
    let x4: f32 = x2 * x2;

    15.5 * x4 * x2 - 40.14 * x4 * x + 31.96 * x4 - 6.868 * x2 * x + 0.4298 * x2 + 0.1191 * x - 0.00232
  };
  let curved: Vec3 = encoded.to_array().map(sigmoid).into();
  let shown: Vec3 = (outset * curved).max(Vec3::ZERO).powf(2.2);

  (from_rec2020 * shown).clamp(Vec3::ZERO, Vec3::ONE)
}

/// Returns a luminance after the grading's `contrast`, which pivots in stops on middle grey as in `graded`.
pub(crate) fn get_graded(luminance: f32, contrast: f32) -> f32 {
  MIDDLE_GREY * (luminance / MIDDLE_GREY).powf(contrast)
}

/// Returns the lowest luminance at which `transform` shows a colour of `hue` above the display's first level,
/// `(1/255)^2.2`.
///
/// It is found by bisection over log2 luminance, since the transform rises with the light.
pub(crate) fn get_least_shown(transform: fn(Vec3) -> Vec3, hue: Vec3) -> f32 {
  let first: f32 = srgb_decoded(1.0 / 255.0);
  let unit: Vec3 = hue / luminance(hue).max(1e-6);
  let (mut low, mut high): (f32, f32) = (-30.0, 0.0);

  for _ in 0..40 {
    let middle: f32 = f32::midpoint(low, high);

    if luminance(transform(unit * middle.exp2())) < first {
      low = middle;
    } else {
      high = middle;
    }
  }

  f32::midpoint(low, high).exp2()
}

/// Returns the stops that make `transform` show a colour of `hue` at luminance `key` as bright as the extended Reinhard
/// curve does, within the given bounds.
///
/// It is found by bisection, since the transform rises with the light.
pub(crate) fn get_key_match(transform: fn(Vec3) -> Vec3, (key, hue): (f32, Vec3), (least, most): (f32, f32)) -> f32 {
  let colour: Vec3 = hue * (key / luminance(hue).max(1e-6));
  let wanted: f32 = luminance(extended_reinhard(colour));
  let (mut low, mut high): (f32, f32) = (least, most);

  for _ in 0..40 {
    let middle: f32 = f32::midpoint(low, high);

    if luminance(transform(colour * middle.exp2())) < wanted {
      low = middle;
    } else {
      high = middle;
    }
  }

  f32::midpoint(low, high)
}

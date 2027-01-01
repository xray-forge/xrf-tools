//! Conversions between display colour and linear light, and luminance, shared by the renderer and the texture tools.

/// Power of the sRGB reference display's transfer, which `common/srgb.wgsl` of `xrf-renderer-features` explains.
pub const SRGB_DISPLAY_POWER: f32 = 2.2;

/// Rec. 709 luminance weights of linear red, green and blue.
pub const LUMINANCE_WEIGHTS: [f32; 3] = [0.2126, 0.7152, 0.0722];

/// Encodes linear light by the sRGB display's transfer, as a colour texture holds it.
pub fn srgb_encoded(linear: f32) -> f32 {
  linear.max(0.0).powf(1.0 / SRGB_DISPLAY_POWER)
}

/// Decodes an sRGB display value to linear light; the power continues past one, for engine lights brighter than white.
pub fn srgb_decoded(encoded: f32) -> f32 {
  encoded.max(0.0).powf(SRGB_DISPLAY_POWER)
}

/// Returns the luminance of a linear colour, by the Rec. 709 weights.
pub fn luminance(colour: [f32; 3]) -> f32 {
  colour
    .iter()
    .zip(LUMINANCE_WEIGHTS)
    .map(|(channel, weight)| channel * weight)
    .sum()
}

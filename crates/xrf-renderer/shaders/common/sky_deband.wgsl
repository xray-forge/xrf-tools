// Smoothing of the sky's textures where their stored steps band, run once a texture is loaded.
//
// Each texel is averaged, a channel at a time, with the taps about it that differ by a few of the steps it is stored
// in. The 8-bit and block-compressed steps of a gradient blend, while a cloud's edge, many steps high, stays. The limit
// is in the textures' own steps, so the result does not depend on the exposure or the hour.

// Largest difference of a channel between a tap and its texel for them to blend: a few of the textures' 8-bit steps, by
// which a block's interpolated colours differ too.
const SKY_DEBAND_STEP: f32 = 4.0 / 255.0;
// Rings of taps about a texel, the first one texel out and each twice as far as the last, and the taps per ring.
const SKY_DEBAND_RINGS: u32 = 4u;
const SKY_DEBAND_TAPS: u32 = 8u;

// Returns a tap's weight per channel: one within a third of `SKY_DEBAND_STEP` of the texel, zero past the whole of it.
fn sky_deband_weight(texel: vec4<f32>, tap: vec4<f32>) -> vec4<f32> {
  return saturate((1.0 - abs(tap - texel) / SKY_DEBAND_STEP) * 1.5);
}

// Returns the offset of tap `index` from its texel, in texels. Every other ring is turned by half a tap so the rings do
// not line up.
fn sky_deband_offset(index: u32) -> vec2<f32> {
  let ring: u32 = index / SKY_DEBAND_TAPS;
  let angle: f32 = (f32(index % SKY_DEBAND_TAPS) + 0.5 * f32(ring % 2u)) * 6.2831853 / f32(SKY_DEBAND_TAPS);

  return vec2<f32>(cos(angle), sin(angle)) * f32(1u << ring);
}

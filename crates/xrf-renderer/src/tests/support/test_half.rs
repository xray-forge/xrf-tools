/// Returns the half float nearest a value from zero up, the largest one past its range.
pub(crate) fn encode_half(value: f32) -> u16 {
  if value >= 65_504.0 {
    return 0x7bff;
  }

  let exponent: f32 = value.log2().floor();

  if exponent < -14.0 {
    return (value * 24.0_f32.exp2()).round() as u16;
  }

  ((exponent as i32 + 15) as u16 * 1024) + ((value / exponent.exp2() - 1.0) * 1024.0).round() as u16
}

/// Returns the value of a half float from zero up.
pub(crate) fn decode_half(bits: u16) -> f32 {
  let (exponent, fraction): (i32, f32) = (i32::from(bits >> 10), f32::from(bits & 0x3ff) / 1024.0);

  if exponent == 0 {
    fraction * 2.0_f32.powi(-14)
  } else {
    (1.0 + fraction) * 2.0_f32.powi(exponent - 15)
  }
}

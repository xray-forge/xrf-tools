/// Conversion of wheel events to pixels.
pub(crate) struct WheelDelta;

impl WheelDelta {
  /// Returns a wheel turn in pixels, counting a line or a page as a browser scrolls it.
  ///
  /// `height` is the viewport height in CSS pixels, the size of a page.
  pub(crate) fn get_pixels(delta_y: f32, delta_mode: u32, height: f32) -> f32 {
    match delta_mode {
      1 => delta_y * 16.0,
      2 => delta_y * height,
      _ => delta_y,
    }
  }
}

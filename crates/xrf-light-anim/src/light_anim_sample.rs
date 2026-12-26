/// Frame and colour of a light animation at a time, as `CLAItem::CalculateRGB` returns them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LightAnimSample {
  /// Frame, negative for a negative time.
  pub frame: i32,
  /// Colour, with the channel order of the method that took the sample.
  pub color: u32,
}

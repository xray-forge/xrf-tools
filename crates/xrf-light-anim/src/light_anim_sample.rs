/// What a light animation shows at a time: the frame the time falls on and the colour there, as `CLAItem::CalculateRGB`
/// answers the one and hands back the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LightAnimSample {
  /// The frame, negative for a negative time as the engine's `fmodf` leaves it.
  pub frame: i32,
  /// The colour, as the method that took the sample orders its channels.
  pub color: u32,
}

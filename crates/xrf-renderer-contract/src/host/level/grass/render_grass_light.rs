/// Baked light of a grass slot, each value from none at 0 to full at [`crate::RenderGrassSlot::FULL`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RenderGrassLight {
  /// Share of the sun that reaches the slot, and the sky's visibility from it.
  pub sun: u8,
  pub sky_visibility: u8,
  /// Colour of the level's own lamps.
  pub red: u8,
  pub green: u8,
  pub blue: u8,
}

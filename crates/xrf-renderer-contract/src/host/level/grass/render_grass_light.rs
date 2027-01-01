/// Baked light of a grass slot, each value from none at 0 to full at [`crate::RenderGrassSlot::FULL`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RenderGrassLight {
  /// Shares of the sun and of the sky's hemisphere that reach the slot.
  pub sun: u8,
  pub hemi: u8,
  /// Colour of the level's own lamps.
  pub red: u8,
  pub green: u8,
  pub blue: u8,
}

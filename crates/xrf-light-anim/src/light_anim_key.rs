use serde::{Deserialize, Serialize};

/// Keyed colour of a light animation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LightAnimKey {
  /// Signed frame of the key; shipped libraries hold keys before frame 0, such as `svet_01`'s at `-1`.
  pub frame: i32,
  /// Colour as stored; a version 0 file holds it as BGR.
  pub color: u32,
}

impl LightAnimKey {
  /// Size of one stored key, in bytes.
  pub const SERIALIZED_SIZE: u64 = 4 + 4;

  /// Returns the red channel, taking the colour as the engine holds it after load.
  pub const fn get_red(&self) -> u8 {
    (self.color >> 16) as u8
  }

  pub const fn get_green(&self) -> u8 {
    (self.color >> 8) as u8
  }

  pub const fn get_blue(&self) -> u8 {
    self.color as u8
  }

  pub const fn get_alpha(&self) -> u8 {
    (self.color >> 24) as u8
  }

  /// Returns the key with red and blue exchanged and alpha kept, as `ELightAnimLibrary::Load` corrects a version 0
  /// colour.
  pub const fn to_swapped_red_blue(self) -> Self {
    Self {
      frame: self.frame,
      color: Self::swap_red_blue(self.color),
    }
  }

  /// Returns `color` with red and blue exchanged, and alpha and green kept.
  pub(crate) const fn swap_red_blue(color: u32) -> u32 {
    (color & 0xFF00_FF00) | ((color & 0x00FF_0000) >> 16) | ((color & 0x0000_00FF) << 16)
  }
}

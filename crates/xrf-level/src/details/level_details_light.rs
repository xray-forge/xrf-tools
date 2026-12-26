use serde::{Deserialize, Serialize};

/// Light of a detail slot, `DetailSlot`'s `c_dir`, `c_hemi`, `c_r`, `c_g` and `c_b`: the sun, the sky and the static
/// lights' colour, each four bits up to [`Self::MAXIMUM`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelDetailsLight {
  pub sun: u8,
  pub hemi: u8,
  pub red: u8,
  pub green: u8,
  pub blue: u8,
}

impl LevelDetailsLight {
  /// Largest value four bits hold.
  pub const MAXIMUM: u8 = 15;

  /// Zero light, which the editor's Build exports in every slot.
  pub const UNLIT: Self = Self {
    sun: 0,
    hemi: 0,
    red: 0,
    green: 0,
    blue: 0,
  };

  /// Quantizes a light value from 0 to 1 to four bits as `DetailSlot::w_qclr(value, 15)` does: rounded down and
  /// clamped, with 0 for NaN.
  pub fn quantize(value: f32) -> u8 {
    ((value * f32::from(Self::MAXIMUM)).floor() as i32).clamp(0, i32::from(Self::MAXIMUM)) as u8
  }

  /// Returns the five values in the slot's packing order, from bit 44 up.
  pub const fn get_values(self) -> [u8; 5] {
    [self.sun, self.hemi, self.red, self.green, self.blue]
  }

  /// Creates a light from five values in the slot's packing order, keeping four bits of each.
  pub const fn from_values(values: [u8; 5]) -> Self {
    Self {
      sun: values[0] & Self::MAXIMUM,
      hemi: values[1] & Self::MAXIMUM,
      red: values[2] & Self::MAXIMUM,
      green: values[3] & Self::MAXIMUM,
      blue: values[4] & Self::MAXIMUM,
    }
  }
}

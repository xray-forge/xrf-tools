use serde::Serialize;
use xrf_game_definition::Definition;

/// A creature's hide against bullets. xray16: the protections of `CBaseMonster`.
#[derive(Clone, Copy, Debug, Definition, PartialEq, Serialize)]
pub struct SkinArmor {
  /// How much piercing a bullet needs to pass it. None stops every bullet to the hit fraction.
  #[field(default = 0.0, min = 0)]
  pub armor: f32,
  /// The share of its power a bullet keeps at least, and all it keeps where the hide stops it.
  #[field(default = 0.1, min = 0)]
  pub hit_fraction: f32,
}

impl Default for SkinArmor {
  /// No hide, a stopped bullet keeping a tenth.
  fn default() -> Self {
    Self {
      armor: 0.0,
      hit_fraction: 0.1,
    }
  }
}

impl SkinArmor {
  /// Returns the power a bullet of `power` and `armor_piercing` strikes through the hide with (`CBaseMonster::Hit`),
  /// and whether it went through: a piercing past the armour keeps the share it passes by, never less than the hit
  /// fraction; one that does not keeps the hit fraction alone.
  pub fn take(&self, power: f32, armor_piercing: f32) -> (f32, bool) {
    // `fis_zero` with `EPS`, X-Ray's 1e-7.
    if self.armor.abs() >= 1e-7 && armor_piercing > self.armor {
      let share: f32 = ((armor_piercing - self.armor) / armor_piercing).max(self.hit_fraction);

      (power * share, true)
    } else {
      (power * self.hit_fraction, false)
    }
  }
}

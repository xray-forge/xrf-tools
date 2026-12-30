use serde::Serialize;
use xrf_game_definition::Definition;

/// Hide of a creature against bullets, which are the hits of every damage type whose armour is `plates`. xray16: the
/// protections of `CBaseMonster`.
#[derive(Clone, Copy, Debug, Definition, PartialEq, Serialize)]
pub struct SkinArmor {
  /// Piercing a bullet needs to pass the hide. At 0, the hide stops every bullet to its hit fraction.
  #[field(default = 0.0, min = 0)]
  pub armor: f32,
  /// Least share of its power that a bullet keeps, and the share it keeps when the hide stops it.
  #[field(default = 0.1, min = 0)]
  pub hit_fraction: f32,
}

impl Default for SkinArmor {
  /// Creates a hide without armour, where a stopped bullet keeps 0.1 of its power.
  fn default() -> Self {
    Self {
      armor: 0.0,
      hit_fraction: 0.1,
    }
  }
}

impl SkinArmor {
  /// Returns the power that a bullet strikes with through the hide, and whether it went through (`CBaseMonster::Hit`).
  ///
  /// A bullet that pierces the hide keeps its excess piercing divided by its piercing, and never less than the hit
  /// fraction. A stopped bullet keeps the hit fraction.
  pub fn take(&self, power: f32, armor_piercing: f32) -> (f32, bool) {
    // X-Ray's `fis_zero` compares with `EPS`, 1e-7.
    if self.armor.abs() >= 1e-7 && armor_piercing > self.armor {
      let share: f32 = ((armor_piercing - self.armor) / armor_piercing).max(self.hit_fraction);

      (power * share, true)
    } else {
      (power * self.hit_fraction, false)
    }
  }
}

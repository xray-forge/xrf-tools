use serde::Serialize;
use xrf_game_config::ConfigReader;

/// A monster's hide against bullets, `CBaseMonster`'s protections from its `protections_sect`: the armour a bullet's
/// piercing must pass, and the share of its power a bullet keeps when it does not.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct SkinArmor {
  /// `skin_armor`, 0 for none.
  pub armor: f32,
  /// `hit_fraction_monster`.
  pub hit_fraction: f32,
}

impl Default for SkinArmor {
  /// No hide, a stopped bullet keeping a tenth, as `CBaseMonster::Load` starts.
  fn default() -> Self {
    Self {
      armor: 0.0,
      hit_fraction: 0.1,
    }
  }
}

impl SkinArmor {
  /// Reads a protections section as `CBaseMonster::Load` does, each key optional.
  pub fn read(section: &mut ConfigReader<'_, '_>) -> Self {
    let fallback: Self = Self::default();

    Self {
      armor: section.read_or("skin_armor", fallback.armor),
      hit_fraction: section.read_or("hit_fraction_monster", fallback.hit_fraction),
    }
  }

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

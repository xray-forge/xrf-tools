use serde::Serialize;
use xrf_game_contract::HitKind;
use xrf_game_definition::Definition;

use crate::definition::armor_bullets::ArmorBullets;
use crate::definition::armor_kind::ArmorKind;
use crate::definition::armor_protection::ArmorProtection;
use crate::definition::armor_wear::ArmorWear;

/// An outfit or helmet as its wearer's hits meet it. Its condition weakens all of it. xray16: `CCustomOutfit` and
/// `CHelmet`.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
#[definition(kind = ArmorKind)]
pub struct ArmorDefinition {
  /// How it meets bullets.
  pub bullets: ArmorBullets,
  /// What it takes off every other kind of hit.
  pub protection: ArmorProtection,
  /// What hits wear its condition by; without it, none do.
  pub wear: ArmorWear,
}

impl ArmorDefinition {
  /// Returns the power a hit of `power` and `armor_piercing` keeps through it on `bone` at `condition`, and what it
  /// wears the item's condition by (`HitThroughArmor`). A bullet meets the bone's armour by the condition: through a
  /// bone without armour whole and wearing nothing; else keeping the hit fraction where it is stopped, or past it the
  /// share it passes by over the piercing scale, held between the hit fraction and whole. Any other kind loses its
  /// protection by the condition, a tenth of it for a kind but a strike, wound or explosion, never below none.
  pub fn take(&self, power: f32, armor_piercing: f32, kind: HitKind, bone: Option<&str>, condition: f32) -> (f32, f32) {
    let kept: f32 = if kind == HitKind::FireWound {
      let armor: f32 = self.bullets.get_armor(bone);

      if armor <= 0.0 {
        return (power, 0.0);
      }

      power * self.bullets.get_kept_share(armor * condition, armor_piercing)
    } else {
      let share: f32 = if matches!(
        kind,
        HitKind::Strike | HitKind::Wound | HitKind::Wound2 | HitKind::Explosion
      ) {
        1.0
      } else {
        0.1
      };

      (power - self.protection.get(kind) * condition * share).max(0.0)
    };

    (kept, power * self.wear.get(kind))
  }
}

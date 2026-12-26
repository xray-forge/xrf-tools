use serde::Serialize;
use xrf_game_contract::HitKind;
use xrf_game_definition::Definition;

use crate::definition::armor_bullets::ArmorBullets;
use crate::definition::armor_kind::ArmorKind;
use crate::definition::armor_protection::ArmorProtection;
use crate::definition::armor_wear::ArmorWear;

/// Protection of an outfit or helmet for its wearer. A lower condition weakens all of it. xray16: `CCustomOutfit` and
/// `CHelmet`.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
#[definition(kind = ArmorKind)]
pub struct ArmorDefinition {
  /// Armour against bullets.
  pub bullets: ArmorBullets,
  /// Protection against every other kind of hit.
  pub protection: ArmorProtection,
  /// Condition lost to hits. Without it, hits wear nothing.
  pub wear: ArmorWear,
}

impl ArmorDefinition {
  /// Returns the power that a hit keeps through the armour on `bone` at `condition`, and the condition it wears off
  /// (`HitThroughArmor`).
  ///
  /// A bullet on a bone without armour keeps its whole power and wears nothing. On an armoured bone it keeps the share
  /// from the bullet settings, with the armour weakened by the condition. Any other hit loses the protection times the
  /// condition, in full for a strike, wound or explosion and 0.1 of it for the other kinds.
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

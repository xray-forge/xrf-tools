use serde::Serialize;
use xrf_game_definition::Definition;

use crate::damage::damage_rule::DamageRule;
use crate::definition::armor_bullets::ArmorBullets;
use crate::definition::armor_kind::ArmorKind;
use crate::definition::armor_rule::ArmorRule;
use crate::definition::damage_type_values::DamageTypeValues;

/// Protection of an outfit or helmet for its wearer, or of a visual that wears its armour as part of the model. A lower
/// condition weakens all of it. xray16: `CCustomOutfit`, `CHelmet` and `SBoneProtections`.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
#[definition(kind = ArmorKind)]
pub struct ArmorDefinition {
  /// Armour against damage types whose armour is `plates`.
  pub bullets: ArmorBullets,
  /// Power taken off a hit of each damage type whose armour is `flat`, at full condition. The type sets the share of it
  /// that counts. A type left out loses nothing.
  pub protection: DamageTypeValues,
  /// Condition lost to a hit of power 1 of each damage type. A type left out wears nothing.
  #[field(min = 0)]
  pub wear: DamageTypeValues,
}

impl ArmorDefinition {
  /// Returns the power that a hit of the type of `rule` keeps through the armour on `bone` at `condition`, and the
  /// condition it wears off (`HitThroughArmor`).
  ///
  /// Under the rule `plates`, a hit on a bone without armour keeps its whole power and wears nothing. On an armoured
  /// bone it keeps the share from the bullet settings, with the armour weakened by the condition. Under `flat` it loses
  /// the protection times the condition and the type's share of it.
  pub fn take(
    &self,
    power: f32,
    armor_piercing: f32,
    rule: &DamageRule,
    bone: Option<&str>,
    condition: f32,
  ) -> (f32, f32) {
    let kept: f32 = match rule.armor {
      ArmorRule::Plates => {
        let armor: f32 = self.bullets.get_armor(bone);

        if armor <= 0.0 {
          return (power, 0.0);
        }

        power * self.bullets.get_kept_share(armor * condition, armor_piercing)
      }
      ArmorRule::Flat => {
        let protection: f32 = self.protection.get(&rule.name).copied().unwrap_or_default();

        (power - protection * condition * rule.armor_share).max(0.0)
      }
      ArmorRule::None => return (power, 0.0),
    };

    (kept, power * self.wear.get(&rule.name).copied().unwrap_or_default())
  }
}

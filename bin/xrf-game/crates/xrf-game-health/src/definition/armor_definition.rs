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
  /// that counts. A type left out has the value of the type it derives from, else loses nothing.
  pub protection: DamageTypeValues,
  /// Condition lost to a hit of power 1 of each damage type. A type left out has the value of the type it derives
  /// from, else wears nothing.
  #[field(min = 0)]
  pub wear: DamageTypeValues,
}

impl ArmorDefinition {
  /// Returns the power taken off a hit of the type of `rule` at full condition, before the type's share of it: 0 unless
  /// its armour is `flat`.
  pub fn get_protection(&self, rule: &DamageRule) -> f32 {
    match rule.armor {
      ArmorRule::Flat => rule.find_value(&self.protection).unwrap_or_default(),
      ArmorRule::Plates | ArmorRule::None => 0.0,
    }
  }

  /// Returns the condition lost to a hit of power 1 of the type of `rule`: 0 for one that passes armour.
  pub fn get_wear(&self, rule: &DamageRule) -> f32 {
    match rule.armor {
      ArmorRule::Flat | ArmorRule::Plates => rule.find_value(&self.wear).unwrap_or_default(),
      ArmorRule::None => 0.0,
    }
  }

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
      ArmorRule::Flat => (power - self.get_protection(rule) * condition * rule.armor_share).max(0.0),
      ArmorRule::None => return (power, 0.0),
    };

    (kept, power * self.get_wear(rule))
  }
}

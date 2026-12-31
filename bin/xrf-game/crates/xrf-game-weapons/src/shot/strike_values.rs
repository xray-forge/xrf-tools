use crate::attribute::weapon_attribute::WeaponAttribute;
use crate::attribute::weapon_modifiers::WeaponModifiers;
use crate::config::weapon_config::WeaponConfig;
use crate::shot::attack_source::AttackSource;
use crate::shot::attack_value::AttackValue;

/// Values of one strike with a weapon on its first target, each with what made it so. The strike lands by them.
#[derive(Clone, Debug, PartialEq)]
pub struct StrikeValues {
  pub power: AttackValue,
  pub impulse: AttackValue,
}

impl StrikeValues {
  /// Weighs a strike with the weapon of `config`, as `modifiers` change its attributes, by a holder whose hits are
  /// multiplied by `damage_dealt`.
  pub fn weigh(modifiers: &WeaponModifiers<'_>, config: &WeaponConfig, damage_dealt: f32) -> Self {
    let [power, impulse]: [AttackValue; 2] =
      modifiers.weigh([WeaponAttribute::HitPower, WeaponAttribute::Impulse], config, false);

    Self {
      power: power.multiply(AttackSource::DamageDealt, damage_dealt),
      impulse,
    }
  }
}

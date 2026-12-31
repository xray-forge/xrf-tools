use crate::attribute::weapon_attribute::WeaponAttribute;
use crate::attribute::weapon_modifiers::WeaponModifiers;
use crate::config::weapon_ballistics::WeaponBallistics;
use crate::config::weapon_config::WeaponConfig;
use crate::definition::ammo_definition::AmmoDefinition;
use crate::shot::attack_source::AttackSource;
use crate::shot::attack_value::AttackValue;
use crate::shot::shot_setup::ShotSetup;

/// Values of one shot of a gun, each with what made it so. Angles are in radians.
///
/// The firearms fire by these values, so what they tell is what is fired. Those of the bullets are of no use to a round
/// that launches a projectile.
#[derive(Clone, Debug, PartialEq)]
pub struct ShotValues {
  /// Hit power of each bullet as it leaves.
  pub power: AttackValue,
  pub impulse: AttackValue,
  /// Bullet speed, in metres a second.
  pub speed: AttackValue,
  /// Greatest flight distance of a bullet, in metres.
  pub range: AttackValue,
  /// Piercing strength, which the round gives and the weapon scales.
  pub armor_piercing: AttackValue,
  /// Dispersion of the weapon and its holder together.
  pub dispersion: AttackValue,
  /// Climb of the view with the first shot of a pull.
  pub climb: AttackValue,
  /// Climb added for each later shot of a pull.
  pub climb_increment: AttackValue,
}

impl ShotValues {
  /// Weighs a shot of `ammo` by the weapon of `config`, as `modifiers` change its attributes.
  pub fn weigh(
    modifiers: &WeaponModifiers<'_>,
    config: &WeaponConfig,
    ammo: &AmmoDefinition,
    setup: &ShotSetup,
  ) -> Self {
    let ballistics: &WeaponBallistics = &config.ballistics;
    let [power, impulse, speed, dispersion, climb, climb_increment]: [AttackValue; 6] =
      modifiers.weigh(WeaponAttribute::ALL, config, setup.is_aiming);

    Self {
      power: power
        .multiply(AttackSource::Round, ammo.hit_factor)
        .multiply(AttackSource::DamageDealt, setup.damage_dealt),
      impulse: impulse.multiply(AttackSource::Round, ammo.impulse_factor),
      speed: speed.multiply(AttackSource::Round, ammo.speed_factor),
      range: AttackValue::new(ballistics.fire_distance).multiply(AttackSource::Round, ammo.distance_factor),
      armor_piercing: AttackValue::new(ammo.armor_piercing)
        .multiply(AttackSource::Weapon, ballistics.armor_piercing_factor),
      dispersion: Self::weigh_dispersion(dispersion, ballistics, ammo, setup.condition, setup.holder_dispersion),
      climb: climb.multiply(AttackSource::Round, ammo.camera_dispersion_factor),
      climb_increment,
    }
  }

  /// Weighs the dispersion of a shot from that of the weapon, `dispersion`: the round's factor, then the wear, which
  /// widens it as the `condition` falls from 1 (`CWeapon::GetBaseDispersion`), then the share of the `holder`, in
  /// radians.
  pub(crate) fn weigh_dispersion(
    dispersion: AttackValue,
    ballistics: &WeaponBallistics,
    ammo: &AmmoDefinition,
    condition: f32,
    holder: f32,
  ) -> AttackValue {
    dispersion
      .multiply(AttackSource::Round, ammo.dispersion_factor)
      .multiply(
        AttackSource::Wear,
        1.0 + ballistics.dispersion_condition_factor * (1.0 - condition),
      )
      .add(AttackSource::Holder, holder)
  }
}

use std::borrow::Cow;

use xrf_game_objects::ObjectItem;
use xrf_math::glam::Vec3;

use crate::attribute::weapon_attribute::WeaponAttribute;
use crate::config::shooter_accuracy::ShooterAccuracy;
use crate::config::weapon_ballistics::WeaponBallistics;
use crate::config::weapon_configs::WeaponConfigs;
use crate::definition::ammo_definition::AmmoDefinition;
use crate::definition::holder_dispersion_factors::HolderDispersionFactors;
use crate::shot::attack_value::AttackValue;
use crate::shot::shot_values::ShotValues;
use crate::system::holder_context::HolderContext;
use crate::system::weapon_shooter::WeaponShooter;
use crate::system::weapons::Weapons;

impl Weapons<'_> {
  /// Speed in metres a second (`VEL_MAX`), and turning in radians a second (`VEL_A_MAX`), that each grow the holder's
  /// dispersion by its whole velocity factor.
  const FULL_SPEED: f32 = 10.0;

  /// Measures the holder's share of the dispersion by its movement and the weapon in hand, and eases its crosshair
  /// toward the whole of it, as X-Ray's `CActor::UpdateCL`. Both keep their values with nothing in hand.
  ///
  /// Only a holder with its own view has a crosshair. For any other, the modifiers on its weapon are not summed here.
  ///
  /// The turning of the view is the change of the eye's direction since the last step over `delta` seconds.
  pub(crate) fn update_dispersion(&mut self, context: &HolderContext<'_>, delta: f32) {
    let view: Vec3 = context.shooter.aim.direction;
    let angular_speed: f32 = if delta > 0.0 {
      (self.view - view).length() / delta
    } else {
      0.0
    };

    self.view = view;

    let configs: &WeaponConfigs = self.share_configs();
    let Some(hand) = self.hand.as_ref() else {
      return;
    };
    let Some(config) = self.find_config(hand, context) else {
      return;
    };
    let ammo: Cow<'_, AmmoDefinition> = context
      .objects
      .get_magazine(hand.get_magazine())
      .and_then(|row| config.get_loaded_ammo(row.ammo_type))
      .map(|entity| configs.get_ammo(entity))
      .unwrap_or_default();
    let holder: f32 = Self::get_shooter_dispersion(
      configs.get_accuracy(),
      &config.ballistics,
      &context.shooter,
      &ammo,
      angular_speed,
      hand.is_aiming,
    );

    self.dispersion.holder = holder;

    if context.view.is_none() {
      return;
    }

    let condition: f32 = context
      .objects
      .get_items()
      .get(hand.get_source())
      .map_or(ObjectItem::NEW_CONDITION, |item| item.condition);
    let [weapon]: [AttackValue; 1] =
      context
        .get_modifiers(hand)
        .weigh([WeaponAttribute::Dispersion], config, hand.is_aiming);
    let target: f32 = ShotValues::weigh_dispersion(weapon, &config.ballistics, &ammo, condition, holder).current;
    let now: u64 = self.now;

    self.dispersion.ease(target, now, config.ballistics.crosshair_inertion);
  }

  /// Returns the holder's share of the dispersion, as X-Ray's `CActor::GetWeaponAccuracy`.
  ///
  /// Aiming down the sights fixes it to the aim value. Otherwise the base times the weapon's factor changes by turning
  /// at `angular_speed` radians a second, speed, moving fast or standing, crouching and buckshot.
  pub fn get_shooter_dispersion(
    accuracy: &ShooterAccuracy,
    ballistics: &WeaponBallistics,
    shooter: &WeaponShooter,
    ammo: &AmmoDefinition,
    angular_speed: f32,
    is_aiming: bool,
  ) -> f32 {
    if is_aiming {
      return accuracy.aim;
    }

    let factors: &HolderDispersionFactors = &ballistics.holder_factors;
    let velocity: f32 = accuracy.velocity_factor * factors.velocity;
    let mut dispersion: f32 = accuracy.base * factors.base;

    dispersion *= 1.0 + angular_speed / Self::FULL_SPEED * velocity;
    dispersion *= 1.0 + shooter.speed / Self::FULL_SPEED * velocity;

    if shooter.is_accelerated || !shooter.is_crouched {
      dispersion *= 1.0 + accuracy.acceleration_factor * factors.acceleration;
    }

    if shooter.is_crouched {
      dispersion *= 1.0 + accuracy.crouch_factor * factors.crouch;

      if !shooter.is_accelerated {
        dispersion *= 1.0 + accuracy.crouch_still_factor * factors.crouch_still;
      }
    }

    if ammo.pellets > 1 {
      dispersion *= factors.buckshot;
    }

    dispersion
  }
}

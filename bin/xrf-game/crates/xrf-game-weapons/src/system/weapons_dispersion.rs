use std::sync::Arc;

use xrf_game_objects::ObjectItem;
use xrf_math::glam::Vec3;

use crate::config::ammo_config::AmmoConfig;
use crate::config::shooter_accuracy::ShooterAccuracy;
use crate::config::weapon_ballistics::WeaponBallistics;
use crate::config::weapon_configs::WeaponConfigs;
use crate::config::weapon_pdm::WeaponPdm;
use crate::system::weapon_shooter::WeaponShooter;
use crate::system::weapons::Weapons;
use crate::system::weapons_context::WeaponsContext;

impl Weapons {
  /// Speed in metres a second, and turning in radians a second, at which the holder's dispersion grows by its whole
  /// velocity factor (`VEL_MAX`, `VEL_A_MAX`).
  const FULL_SPEED: f32 = 10.0;

  /// Eases the player's dispersion toward what the weapon in hand and the way the player moves give, as
  /// `CActor::UpdateCL` sets it every frame; with nothing in hand it holds. The view turns by how far the eye's forward
  /// moved since the last step over `delta` seconds, as the eye's update measures it every frame.
  pub(crate) fn update_dispersion(&mut self, context: &WeaponsContext<'_>, delta: f32) {
    let view: Vec3 = context.shooter.aim.direction;
    let angular_speed: f32 = if delta > 0.0 {
      (self.view - view).length() / delta
    } else {
      0.0
    };

    self.view = view;

    let configs: Arc<WeaponConfigs> = self.share_configs();
    let Some(hand) = self.hand.as_ref() else {
      return;
    };
    let Some(config) = configs.get(&hand.section) else {
      return;
    };
    let condition: f32 = context
      .objects
      .get_items()
      .get(hand.item)
      .map_or(ObjectItem::NEW_CONDITION, |item| item.condition);
    let ammo: AmmoConfig = context
      .objects
      .get_weapons()
      .get(hand.item)
      .and_then(|row| config.ammo_classes.get(usize::from(row.ammo_type)))
      .map(|section| configs.get_ammo(section).into_owned())
      .unwrap_or_default();
    let holder: f32 = Self::get_shooter_dispersion(
      (configs.get_accuracy(), &config.ballistics),
      (&context.shooter, &ammo),
      (angular_speed, hand.is_zoomed),
    );
    let target: f32 = Self::get_weapon_dispersion(&config.ballistics, (&ammo, condition)) + holder;
    let now: u64 = self.now;

    self.dispersion.holder = holder;
    self
      .dispersion
      .ease(target, (now, config.ballistics.crosshair_inertion));
  }

  /// `CWeapon::GetBaseDispersion`: the base, by the round's factor, widened as wear takes the condition from 1.
  pub fn get_weapon_dispersion(ballistics: &WeaponBallistics, (ammo, condition): (&AmmoConfig, f32)) -> f32 {
    ballistics.dispersion_base
      * ammo.dispersion_factor
      * (1.0 + ballistics.dispersion_condition_factor * (1.0 - condition))
  }

  /// `CActor::GetWeaponAccuracy`: aiming down the sights holds it to the aim's; else the base by the weapon's, grown by
  /// turning at `angular_speed` radians a second and by speed, by moving fast or standing, and by crouching, still the
  /// more, then by buckshot.
  pub fn get_shooter_dispersion(
    (accuracy, ballistics): (&ShooterAccuracy, &WeaponBallistics),
    (shooter, ammo): (&WeaponShooter, &AmmoConfig),
    (angular_speed, is_aiming): (f32, bool),
  ) -> f32 {
    if is_aiming {
      return accuracy.aim;
    }

    let pdm: &WeaponPdm = &ballistics.pdm;
    let velocity: f32 = accuracy.velocity_factor * pdm.velocity;
    let mut dispersion: f32 = accuracy.base * pdm.base;

    dispersion *= 1.0 + angular_speed / Self::FULL_SPEED * velocity;
    dispersion *= 1.0 + shooter.speed / Self::FULL_SPEED * velocity;

    if shooter.is_accelerated || !shooter.is_crouched {
      dispersion *= 1.0 + accuracy.acceleration_factor * pdm.acceleration;
    }

    if shooter.is_crouched {
      dispersion *= 1.0 + accuracy.crouch_factor * pdm.crouch;

      if !shooter.is_accelerated {
        dispersion *= 1.0 + accuracy.crouch_still_factor * pdm.crouch_still;
      }
    }

    if ammo.pellets > 1 {
      dispersion *= pdm.buckshot;
    }

    dispersion
  }
}

use xrf_game_attributes::{AttributeDefinition, AttributeRange, AttributeRegistry};

use crate::config::camera_recoil::CameraRecoil;
use crate::config::weapon_config::WeaponConfig;

/// Attribute of a weapon in its holder's hands. Its base is in the weapon's definition, and items and effects modify
/// it by its name.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum WeaponAttribute {
  HitPower,
  Impulse,
  BulletSpeed,
  Dispersion,
  Recoil,
  RecoilIncrement,
}

impl WeaponAttribute {
  /// Every attribute of a weapon, in the order they are declared and shown.
  pub const ALL: [Self; 6] = [
    Self::HitPower,
    Self::Impulse,
    Self::BulletSpeed,
    Self::Dispersion,
    Self::Recoil,
    Self::RecoilIncrement,
  ];

  /// Adds the attributes of firearms to `registry`, which must happen before a definition that may modify them is read.
  pub fn declare_all(registry: &mut AttributeRegistry) {
    for attribute in Self::ALL {
      registry.declare(AttributeDefinition::configured(
        attribute.get_name(),
        attribute.get_help(),
        attribute.get_range(),
      ));
    }
  }

  /// Returns the name that definitions modify it by.
  pub const fn get_name(self) -> &'static str {
    match self {
      Self::HitPower => "weapon_hit_power",
      Self::Impulse => "weapon_impulse",
      Self::BulletSpeed => "weapon_bullet_speed",
      Self::Dispersion => "weapon_dispersion",
      Self::Recoil => "weapon_recoil",
      Self::RecoilIncrement => "weapon_recoil_increment",
    }
  }

  const fn get_help(self) -> &'static str {
    match self {
      Self::HitPower => "Damage of a shot, before the factor of its round, or of a strike",
      Self::Impulse => "Impulse of a hit, before the factor of its round, or of a strike",
      Self::BulletSpeed => "Bullet speed in metres a second, before the factor of its round",
      Self::Dispersion => "Dispersion of the weapon itself, in degrees",
      Self::Recoil => "Climb of the view with a shot, in degrees",
      Self::RecoilIncrement => "Climb added for each later shot of a pull, in degrees",
    }
  }

  /// Returns the range of its value. A climb may be negative, as of a gun that settles through a pull.
  pub(crate) const fn get_range(self) -> AttributeRange {
    match self {
      Self::Recoil | Self::RecoilIncrement => AttributeRange::ANY,
      Self::HitPower | Self::Impulse | Self::BulletSpeed | Self::Dispersion => AttributeRange::NON_NEGATIVE,
    }
  }

  /// Returns whether it is an angle: definitions give it in degrees, and the firearms read it in radians.
  pub const fn is_angle(self) -> bool {
    matches!(self, Self::Dispersion | Self::Recoil | Self::RecoilIncrement)
  }

  /// Lists the attributes that the weapon of `config` has: all for a gun, those of its hit for one that strikes, and
  /// none for one that is thrown.
  pub fn list_of(config: &WeaponConfig) -> &'static [Self] {
    if config.is_gun() {
      &Self::ALL
    } else if config.strike.is_some() {
      &[Self::HitPower, Self::Impulse]
    } else {
      &[]
    }
  }

  /// Returns its base for the weapon of `config`, with the recoil of aiming where `is_aiming`. Angles are in radians.
  pub const fn get_base(self, config: &WeaponConfig, is_aiming: bool) -> f32 {
    let recoil: &CameraRecoil = config.get_recoil(is_aiming);

    match (self, &config.strike) {
      (Self::HitPower, Some(strike)) => strike.hit.power,
      (Self::Impulse, Some(strike)) => strike.hit.impulse,
      (Self::HitPower, None) => config.ballistics.hit_power,
      (Self::Impulse, None) => config.ballistics.hit_impulse,
      (Self::BulletSpeed, _) => config.ballistics.bullet_speed,
      (Self::Dispersion, _) => config.ballistics.dispersion_base,
      (Self::Recoil, _) => recoil.dispersion,
      (Self::RecoilIncrement, _) => recoil.dispersion_increment,
    }
  }
}

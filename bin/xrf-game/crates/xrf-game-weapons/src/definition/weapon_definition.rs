use xrf_game_definition::{Definition, DefinitionReference};

use crate::definition::ammo_kind::AmmoKind;
use crate::definition::weapon_addons_definition::WeaponAddonsDefinition;
use crate::definition::weapon_aim::WeaponAim;
use crate::definition::weapon_bullet::WeaponBullet;
use crate::definition::weapon_definition_kind::WeaponDefinitionKind;
use crate::definition::weapon_dispersion_definition::WeaponDispersionDefinition;
use crate::definition::weapon_fire::WeaponFire;
use crate::definition::weapon_hud_kind::WeaponHudKind;
use crate::definition::weapon_kind::WeaponKind;
use crate::definition::weapon_misfire::WeaponMisfire;
use crate::definition::weapon_muzzle::WeaponMuzzle;
use crate::definition::weapon_recoil_definition::WeaponRecoilDefinition;
use crate::definition::weapon_reload::WeaponReload;
use crate::definition::weapon_sounds::WeaponSounds;
use crate::definition::weapon_wear::WeaponWear;
use crate::definition::weapon_zoom_recoil_definition::WeaponZoomRecoilDefinition;

/// A firearm: how it fires, loads and wears, which addons it takes, and what is seen and heard of it.
#[derive(Clone, Debug, Definition, PartialEq)]
#[definition(kind = WeaponDefinitionKind)]
pub struct WeaponDefinition {
  /// How it loads and moves.
  pub kind: WeaponKind,
  /// The ammo it takes, the first what a new one is loaded with.
  pub ammo: Vec<DefinitionReference<AmmoKind>>,
  /// Rounds it holds when full.
  #[field(min = 1)]
  pub magazine_size: u16,
  /// How fast it fires, and in which modes.
  pub fire: WeaponFire,
  /// How it is loaded.
  pub reload: WeaponReload,
  /// How its bullets fly and hit.
  pub bullet: WeaponBullet,
  /// How wide its shots scatter.
  pub dispersion: WeaponDispersionDefinition,
  /// How its shots move the view from the hip.
  pub recoil: WeaponRecoilDefinition,
  /// How that differs down the sights.
  pub zoom_recoil: WeaponZoomRecoilDefinition,
  /// How it jams as it wears.
  pub misfire: WeaponMisfire,
  /// What its shots wear off it.
  pub wear: WeaponWear,
  /// The addons it takes.
  pub addons: WeaponAddonsDefinition,
  /// How it is drawn in the player's hands.
  pub hud: DefinitionReference<WeaponHudKind>,
  /// How much of the view the player sees it and the hands through, from top to bottom.
  #[field(default = 37.35, above = 0, below = 180, unit = "degrees")]
  pub hud_field_of_view: f32,
  /// How it is aimed down its sights.
  pub aim: WeaponAim,
  /// What a shot leaves at its muzzle.
  pub muzzle: WeaponMuzzle,
  /// What it sounds like.
  pub sounds: WeaponSounds,
}

use xrf_game_contract::EntityKind;
use xrf_game_definition::{Definition, DefinitionReference};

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

/// Firearm: its loading, firing, wear, addons, first-person look and sounds.
#[derive(Clone, Debug, Definition, PartialEq)]
#[definition(kind = WeaponDefinitionKind)]
pub struct WeaponDefinition {
  /// Way the weapon loads and moves.
  pub kind: WeaponKind,
  /// Entities of the ammo the weapon takes, at least one. A new weapon is loaded with the first.
  pub ammo: Vec<DefinitionReference<EntityKind>>,
  /// Rounds in a full magazine.
  #[field(min = 1)]
  pub magazine_size: u16,
  /// Fire rate and fire modes.
  pub fire: WeaponFire,
  /// Reloading.
  pub reload: WeaponReload,
  /// Flight and hit values of the bullets.
  pub bullet: WeaponBullet,
  /// Dispersion of the shots.
  pub dispersion: WeaponDispersionDefinition,
  /// View recoil from the hip.
  pub recoil: WeaponRecoilDefinition,
  /// View recoil values that differ while aiming.
  pub zoom_recoil: WeaponZoomRecoilDefinition,
  /// Jamming as the weapon wears.
  pub misfire: WeaponMisfire,
  /// Condition lost by the shots.
  pub wear: WeaponWear,
  /// Addons the weapon takes.
  pub addons: WeaponAddonsDefinition,
  /// First-person look in the player's hands.
  pub hud: DefinitionReference<WeaponHudKind>,
  /// Vertical field of view of the hands and the weapon.
  #[field(default = 37.35, above = 0, below = 180, unit = "degrees")]
  pub hud_field_of_view: f32,
  /// Aiming down the sights.
  pub aim: WeaponAim,
  /// Flame, smoke and flash of a shot.
  pub muzzle: WeaponMuzzle,
  /// Sounds of the weapon.
  pub sounds: WeaponSounds,
}

use xrf_game_contract::EntityKind;
use xrf_game_definition::{Definition, DefinitionReference};

use crate::definition::weapon_aim::WeaponAim;
use crate::definition::weapon_aim_recoil_definition::WeaponAimRecoilDefinition;
use crate::definition::weapon_bullet::WeaponBullet;
use crate::definition::weapon_definition_kind::WeaponDefinitionKind;
use crate::definition::weapon_dispersion_definition::WeaponDispersionDefinition;
use crate::definition::weapon_fire::WeaponFire;
use crate::definition::weapon_fitted_secondary::WeaponFittedSecondary;
use crate::definition::weapon_hud_kind::WeaponHudKind;
use crate::definition::weapon_launch::WeaponLaunch;
use crate::definition::weapon_misfire::WeaponMisfire;
use crate::definition::weapon_muzzle::WeaponMuzzle;
use crate::definition::weapon_recoil_definition::WeaponRecoilDefinition;
use crate::definition::weapon_reload::WeaponReload;
use crate::definition::weapon_sight::WeaponSight;
use crate::definition::weapon_sounds::WeaponSounds;
use crate::definition::weapon_throw::WeaponThrow;
use crate::definition::weapon_wear::WeaponWear;

/// Weapon held in the hands: how it attacks, its first-person look and sounds. What fits it is the item's to say, in
/// its slots.
///
/// One that takes `ammo` fires it, and needs `magazine_size`, `fire`, `dispersion`, `recoil`, `misfire` and `wear`. One
/// with a `throw` is thrown itself, and has none of those.
#[derive(Clone, Debug, Definition, PartialEq)]
#[definition(kind = WeaponDefinitionKind)]
pub struct WeaponDefinition {
  /// Entities of the ammo the weapon fires. A new weapon is loaded with the first.
  pub ammo: Vec<DefinitionReference<EntityKind>>,
  /// Rounds in a full magazine.
  #[field(min = 1)]
  pub magazine_size: Option<u16>,
  /// Fire rate and fire modes.
  pub fire: Option<WeaponFire>,
  /// Reloading.
  pub reload: WeaponReload,
  /// Flight and hit values of the bullets. Only a weapon whose rounds all launch projectiles needs none.
  pub bullet: Option<WeaponBullet>,
  /// Launch of projectiles, for a weapon with rounds that name one.
  pub launch: Option<WeaponLaunch>,
  /// Throw of the weapon itself, as of a grenade.
  pub throw: Option<WeaponThrow>,
  /// Dispersion of the shots.
  pub dispersion: Option<WeaponDispersionDefinition>,
  /// View recoil from the hip.
  pub recoil: Option<WeaponRecoilDefinition>,
  /// View recoil values that differ while aiming.
  pub aim_recoil: WeaponAimRecoilDefinition,
  /// Jamming as the weapon wears.
  pub misfire: Option<WeaponMisfire>,
  /// Condition lost by the shots.
  pub wear: Option<WeaponWear>,
  /// First-person look in the player's hands. Only a second attack needs none, and then has that of the weapon it is
  /// an attack of.
  pub hud: Option<DefinitionReference<WeaponHudKind>>,
  /// Vertical field of view of the hands and the weapon.
  #[field(default = 37.35, above = 0, below = 180, unit = "degrees")]
  pub hud_field_of_view: f32,
  /// Aiming down the sights.
  pub aim: WeaponAim,
  /// Sight of the weapon itself, open or a scope built in. Without one, aiming magnifies nothing.
  pub sight: Option<WeaponSight>,
  /// Flame, smoke and flash of a shot.
  pub muzzle: WeaponMuzzle,
  /// Flame, smoke and flash of a suppressed shot, instead of those of `muzzle`.
  pub suppressed_muzzle: WeaponMuzzle,
  /// Whether every shot is suppressed, by a part built into the weapon.
  #[field(default = false)]
  pub is_suppressed: bool,
  /// Sounds of the weapon.
  pub sounds: WeaponSounds,
  /// Second attack built into the weapon, which the player switches to, as a grenade launcher under its barrel. It
  /// loads, fires and sounds by its own definition, is held and aimed as the weapon is, never jams, and stays in the
  /// last of its fire modes.
  pub secondary: Option<DefinitionReference<WeaponDefinitionKind>>,
  /// Look and sounds of the weapon while an attachment gives it a second attack.
  pub fitted_secondary: WeaponFittedSecondary,
}

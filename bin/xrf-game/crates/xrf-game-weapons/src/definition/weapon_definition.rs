use xrf_game_definition::{Definition, DefinitionReference};

use crate::definition::weapon_aim::WeaponAim;
use crate::definition::weapon_definition_kind::WeaponDefinitionKind;
use crate::definition::weapon_fitted_secondary::WeaponFittedSecondary;
use crate::definition::weapon_gun::WeaponGun;
use crate::definition::weapon_hud_kind::WeaponHudKind;
use crate::definition::weapon_sight::WeaponSight;
use crate::definition::weapon_sounds::WeaponSounds;
use crate::definition::weapon_strike::WeaponStrike;
use crate::definition::weapon_throw::WeaponThrow;

/// Weapon held in the hands: how it attacks, its first-person look and sounds. What fits it is the item's to say, in
/// its slots.
///
/// It attacks in one way, by the one part of `gun`, `throw` and `strike` that it has.
#[derive(Clone, Debug, Definition, PartialEq)]
#[definition(kind = WeaponDefinitionKind)]
pub struct WeaponDefinition {
  /// Shooting, for a weapon that loads rounds.
  pub gun: Option<WeaponGun>,
  /// Throw of the weapon itself, as of a grenade.
  pub throw: Option<WeaponThrow>,
  /// Strike with the weapon, as of a knife.
  pub strike: Option<WeaponStrike>,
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
  /// Sounds of the weapon.
  pub sounds: WeaponSounds,
  /// Second attack built into the weapon. The player switches to one that shoots, as a grenade launcher under the
  /// barrel. It loads, fires and sounds by its own definition, is held and aimed as the weapon is, never jams, and
  /// stays in the last of its fire modes. A strike is made at once, as a knife's stab.
  pub secondary: Option<DefinitionReference<WeaponDefinitionKind>>,
  /// Look and sounds of the weapon while an attachment gives it a second attack.
  pub fitted_secondary: WeaponFittedSecondary,
}

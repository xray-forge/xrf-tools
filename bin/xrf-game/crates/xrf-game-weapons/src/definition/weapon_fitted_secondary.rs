use xrf_game_definition::{Definition, DefinitionReference};

use crate::definition::weapon_hud_kind::WeaponHudKind;
use crate::definition::weapon_sounds::WeaponSounds;

/// Look and sounds of a weapon while an attachment in it has a second attack. The hands hold and load an attachment
/// otherwise on each weapon, so they are the weapon's to say.
#[derive(Clone, Debug, Default, Definition, Eq, PartialEq)]
pub struct WeaponFittedSecondary {
  /// First-person look during the weapon's own attack. Defaults to `hud` of the weapon.
  pub hud: Option<DefinitionReference<WeaponHudKind>>,
  /// First-person look during the second attack. Defaults to `hud` of the weapon.
  pub secondary_hud: Option<DefinitionReference<WeaponHudKind>>,
  /// Sounds of the second attack, each instead of the attachment's own.
  pub sounds: WeaponSounds,
}

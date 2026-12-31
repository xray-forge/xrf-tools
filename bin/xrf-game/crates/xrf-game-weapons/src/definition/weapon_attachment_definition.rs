use serde::Serialize;
use xrf_game_definition::{Definition, DefinitionReference};

use crate::definition::weapon_attachment_kind::WeaponAttachmentKind;
use crate::definition::weapon_definition_kind::WeaponDefinitionKind;
use crate::definition::weapon_sight::WeaponSight;

/// Effect of an item on the weapon it is fitted in, beside the numbers that its gear modifies.
#[derive(Clone, Debug, Default, Definition, PartialEq, Serialize)]
#[definition(kind = WeaponAttachmentKind)]
pub struct WeaponAttachmentDefinition {
  /// Whether it suppresses the shots: they have the weapon's suppressed sounds and muzzle effects.
  #[field(default = false)]
  pub is_suppressing: bool,
  /// Sight of a scope, which the weapon is aimed through instead of its own.
  pub sight: Option<WeaponSight>,
  /// Second attack that it gives the weapon, as a grenade launcher does, instead of one built into the weapon. Its
  /// magazine is the item's own, and is unloaded when the item is taken off.
  pub secondary: Option<DefinitionReference<WeaponDefinitionKind>>,
}

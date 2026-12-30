use serde::Serialize;
use xrf_game_definition::Definition;

use crate::definition::weapon_attachment_kind::WeaponAttachmentKind;

/// What an item does to the weapon it is fitted in, beside the numbers that its gear modifies.
#[derive(Clone, Copy, Debug, Default, Definition, Eq, PartialEq, Serialize)]
#[definition(kind = WeaponAttachmentKind)]
pub struct WeaponAttachmentDefinition {
  /// Whether it suppresses the shots: they have the weapon's suppressed sounds and muzzle effects.
  #[field(default = false)]
  pub is_suppressing: bool,
}

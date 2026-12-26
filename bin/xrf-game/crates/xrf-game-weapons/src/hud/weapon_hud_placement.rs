use serde::Serialize;
use xrf_game_definition::Definition;

use crate::hud::weapon_hud_offset::WeaponHudOffset;
use crate::hud::weapon_hud_transform::WeaponHudTransform;

/// Placement of the hands and the weapon in a widescreen view, at rest and while aiming. xray16:
/// `hud_item_measures::load`.
#[derive(Clone, Copy, Debug, Default, Definition, PartialEq, Serialize)]
pub struct WeaponHudPlacement {
  /// Placement of the hands relative to the eye.
  pub hands: WeaponHudTransform,
  /// Placement of the weapon relative to the bone of the hands that holds it.
  pub item: WeaponHudTransform,
  /// Index of the hands' bone that holds the weapon, from 0.
  #[field(default = 0)]
  pub anchor: u16,
  /// Offset of the hands at rest.
  pub rest_offset: WeaponHudOffset,
  /// Offset of the hands while aiming.
  pub aim_offset: WeaponHudOffset,
}

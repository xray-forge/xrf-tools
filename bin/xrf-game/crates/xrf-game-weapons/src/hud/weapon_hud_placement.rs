use serde::Serialize;
use xrf_game_definition::Definition;

use crate::hud::weapon_hud_offset::WeaponHudOffset;
use crate::hud::weapon_hud_transform::WeaponHudTransform;

/// Where the hands stand before the eye and the weapon on the hands, and how far aiming moves them, in a widescreen
/// view. xray16: `hud_item_measures::load`.
#[derive(Clone, Copy, Debug, Default, Definition, PartialEq, Serialize)]
pub struct WeaponHudPlacement {
  /// The hands from the eye.
  pub hands: WeaponHudTransform,
  /// The weapon from the hands' bone it hangs from.
  pub item: WeaponHudTransform,
  /// Which of the hands' bones for holding things the weapon hangs from, the first being 0.
  #[field(default = 0)]
  pub anchor: u16,
  /// How far the hands are moved at rest.
  pub rest_offset: WeaponHudOffset,
  /// How far the hands are moved while aiming.
  pub aim_offset: WeaponHudOffset,
}

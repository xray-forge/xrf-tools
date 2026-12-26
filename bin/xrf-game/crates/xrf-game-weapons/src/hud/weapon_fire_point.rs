use serde::Serialize;
use xrf_game_definition::Definition;
use xrf_math::glam::Vec3;

/// Where a weapon's first-person model fires from: a point in one of its bones' space, which its flame, smoke and flash
/// stand at. xray16: `hud_item_measures::load`.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct WeaponFirePoint {
  /// The bone it moves with.
  #[field(default = "wpn_body")]
  pub bone: String,
  /// Where it stands from the bone: right, up and ahead.
  #[field(unit = "metres")]
  pub offset: Vec3,
}

use serde::Serialize;
use xrf_game_definition::Definition;
use xrf_math::glam::Vec3;

/// Point of the first-person model that the flame, smoke and flash of a shot come from. xray16:
/// `hud_item_measures::load`.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct WeaponFirePoint {
  /// Bone the point moves with.
  #[field(default = "wpn_body")]
  pub bone: String,
  /// Offset from the bone: right, up and ahead.
  #[field(unit = "metres")]
  pub offset: Vec3,
}

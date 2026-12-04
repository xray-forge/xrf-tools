use xrf_math::glam::Vec3;

/// Where a weapon's first-person model fires from, as `hud_item_measures::load` reads it: a point in one of its bones'
/// space, which its flame, smoke and flash stand at.
#[derive(Clone, Debug, PartialEq)]
pub struct WeaponFirePoint {
  /// The bone (`fire_bone`, `wpn_body` where it names none).
  pub bone: String,
  /// The point in the bone's space, in engine space (`fire_point`).
  pub offset: Vec3,
}

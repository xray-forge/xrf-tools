use xrf_game_serialization::StateSerialize;
use xrf_math::glam::Vec3;

/// Origin and direction of a shot in engine space, from the holder's fire point as `CWeapon::FireTrace` takes it
/// (`g_fireParams`).
#[derive(Clone, Copy, Debug, PartialEq, StateSerialize)]
pub struct ShotAim {
  pub origin: Vec3,
  /// Unit vector.
  pub direction: Vec3,
}

impl Default for ShotAim {
  /// Returns an aim from the origin along +Z, the first direction of an eye (`vPrevCamDir`).
  fn default() -> Self {
    Self {
      origin: Vec3::ZERO,
      direction: Vec3::Z,
    }
  }
}

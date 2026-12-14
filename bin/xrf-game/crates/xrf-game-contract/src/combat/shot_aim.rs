use xrf_game_archive::Archived;
use xrf_math::glam::Vec3;

/// Where a shot leaves from and toward, in engine space, as `CWeapon::FireTrace` takes its holder's fire point and
/// direction (`g_fireParams`).
#[derive(Clone, Copy, Debug, PartialEq, Archived)]
pub struct ShotAim {
  pub origin: Vec3,
  /// Unit length.
  pub direction: Vec3,
}

impl Default for ShotAim {
  /// From the origin along +Z, the eye's first direction (`vPrevCamDir`).
  fn default() -> Self {
    Self {
      origin: Vec3::ZERO,
      direction: Vec3::Z,
    }
  }
}

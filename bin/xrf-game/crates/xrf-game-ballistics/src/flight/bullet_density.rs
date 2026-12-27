use xrf_game_serialization::StateSerialize;
use xrf_math::glam::Vec3;

/// Material a bullet entered through a face's front, which slows it until the next face it meets
/// (`SBullet::density_mode`).
#[derive(Clone, Copy, Debug, PartialEq, StateSerialize)]
pub struct BulletDensity {
  /// Point of entry.
  pub begin: Vec3,
  /// Speed in m/s lost per metre inside.
  pub factor: f32,
}

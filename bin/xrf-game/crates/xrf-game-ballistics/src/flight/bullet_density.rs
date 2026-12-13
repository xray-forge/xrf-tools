use xrf_game_objects::Archived;
use xrf_math::glam::Vec3;

/// A bullet inside a material it entered by a face's front, which slows it by the way it goes there until it leaves
/// through a face's back (`SBullet::density_mode`).
#[derive(Clone, Copy, Debug, PartialEq, Archived)]
pub struct BulletDensity {
  /// Where it went in.
  pub begin: Vec3,
  /// Speed lost a metre inside.
  pub factor: f32,
}

use std::f32::consts::{PI, TAU};

use xrf_math::glam::Vec3;
use xrf_random::RandomStream;

use crate::system::ballistics::Ballistics;

impl Ballistics<'_> {
  /// Divisor that corrects the deviation of the rejection draw, from `_nrand`.
  const NORMAL_SPREAD: f32 = 0.7975;

  /// Turns `direction` by a roughly normal angle in radians, toward an evenly drawn side (`random_dir` in
  /// `WeaponFire.cpp`).
  ///
  /// The deviation is a third of `dispersion`, and the angle is at most `dispersion`.
  pub(crate) fn disperse(direction: Vec3, dispersion: f32, random: &mut RandomStream) -> Vec3 {
    let angle: f32 = Self::draw_normal(dispersion / 3.0, random).clamp(-dispersion, dispersion);
    let side: f32 = random.next_f32() * PI;
    let radius: f32 = angle.tan();
    let (up, right): (Vec3, Vec3) = Self::get_basis(direction);

    (direction + up * (radius * side.sin()) + right * (radius * side.cos())).normalize_or(direction)
  }

  /// Turns `axis` toward a random direction by up to the tangent of `angle` (`Fvector::random_dir` about an axis).
  ///
  /// The random direction is denser near the z axis than an even one, as `z` is the cosine of an evenly drawn angle.
  pub(crate) fn scatter(axis: Vec3, angle: f32, random: &mut RandomStream) -> Vec3 {
    let z: f32 = (random.next_f32() * PI).cos();
    let around: f32 = random.next_f32() * TAU;
    let radius: f32 = (1.0 - z * z).sqrt();
    let toward: Vec3 = Vec3::new(radius * around.cos(), radius * around.sin(), z);

    (axis + toward * (random.next_f32() * angle.tan())).normalize_or(axis)
  }

  /// Draws a roughly normal value of `deviation` by rejection from the exponential, with an even sign (`_nrand`). A
  /// zero deviation gives zero.
  fn draw_normal(deviation: f32, random: &mut RandomStream) -> f32 {
    if deviation == 0.0 {
      return 0.0;
    }

    let mut draw: f32;

    loop {
      // The range is (0, 1], so the logarithm stays finite.
      draw = -(1.0 - random.next_f32()).ln();

      if random.next_f32() <= (-(draw - 1.0) * (draw - 1.0) * 0.5).exp() {
        break;
      }
    }

    let magnitude: f32 = draw * deviation / Self::NORMAL_SPREAD;

    if random.chance(0.5) { magnitude } else { -magnitude }
  }

  /// Returns two unit vectors perpendicular to `direction` and to each other (`Fvector::generate_orthonormal_basis`).
  fn get_basis(direction: Vec3) -> (Vec3, Vec3) {
    let up: Vec3 = if direction.x.abs() >= direction.y.abs() {
      Vec3::new(-direction.z, 0.0, direction.x) / (direction.x * direction.x + direction.z * direction.z).sqrt()
    } else {
      Vec3::new(0.0, direction.z, -direction.y) / (direction.y * direction.y + direction.z * direction.z).sqrt()
    };

    (up, up.cross(direction))
  }
}

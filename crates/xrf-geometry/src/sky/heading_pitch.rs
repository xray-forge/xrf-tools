use xrf_math::{Affine3d, Vector3d};

/// A direction as a heading about the vertical axis and a pitch from the horizon, in radians, as the level options hold
/// the sun's and a light's rotation its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeadingPitch {
  pub heading: f32,
  pub pitch: f32,
}

impl HeadingPitch {
  /// Returns the angles of a unit `direction`, the inverse of [`Self::get_direction`], with the heading in `[0, 2π)` as
  /// the level options hold it. The range matters: [`crate::Sky::get_sun`] computes with the heading's value, so a
  /// heading a full turn apart gives another sun.
  pub fn of_direction(direction: &Vector3d) -> Self {
    Self {
      heading: (-direction.x).atan2(direction.z).rem_euclid(std::f32::consts::TAU),
      pitch: direction.y.clamp(-1.0, 1.0).asin(),
    }
  }

  /// Returns the direction a rotation of these angles looks along, `Fvector::setHP(heading, pitch)`.
  pub fn get_direction(&self) -> Vector3d {
    Affine3d::from_heading_pitch_bank(self.heading, self.pitch, 0.0).z_axis
  }
}

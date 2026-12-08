use xrf_math::{Affine3d, Vector3d};

/// A direction as the level options hold the sun's and a light's rotation holds its own: a heading about the vertical
/// axis and a pitch from the horizon, in radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeadingPitch {
  pub heading: f32,
  pub pitch: f32,
}

impl HeadingPitch {
  /// The angles of a unit `direction`, [`Self::get_direction`] undone, the heading in `[0, 2π)` as the level options
  /// hold it: [`crate::Sky::get_sun`] takes each sample from the heading's value, not its direction alone, so a heading
  /// a turn apart gives another sun.
  pub fn of_direction(direction: &Vector3d) -> Self {
    Self {
      heading: (-direction.x).atan2(direction.z).rem_euclid(std::f32::consts::TAU),
      pitch: direction.y.clamp(-1.0, 1.0).asin(),
    }
  }

  /// `Fvector::setHP(heading, pitch)`: the direction a rotation of these angles looks along.
  pub fn get_direction(&self) -> Vector3d {
    Affine3d::from_heading_pitch_bank(self.heading, self.pitch, 0.0).z_axis
  }
}

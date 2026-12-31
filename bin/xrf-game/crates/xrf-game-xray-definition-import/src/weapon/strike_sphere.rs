use xrf_math::glam::Vec3;

/// Sphere ahead of the eye whose creatures a knife strikes in X-Ray.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StrikeSphere {
  /// Direction to its centre from the eye, along +Z ahead, of unit length.
  pub(crate) direction: Vec3,
  /// Distance to its centre, in metres.
  pub(crate) distance: f32,
  pub(crate) radius: f32,
}

impl StrikeSphere {
  /// Returns the least and greatest angle to the left that hold it, in radians. They widen as it lies higher or lower,
  /// up to every angle for one straight above or below.
  pub(crate) fn get_yaw(self) -> [f32; 2] {
    let yaw: f32 = -self.direction.x.atan2(self.direction.z);
    let across: f32 = self.direction.x.hypot(self.direction.z) * self.distance;
    let angle: f32 = Self::get_half_angle(self.radius, across);

    [yaw - angle, yaw + angle]
  }

  /// Returns the least and greatest angle up that hold it, in radians.
  pub(crate) fn get_pitch(self) -> [f32; 2] {
    let pitch: f32 = self.direction.y.asin();
    let angle: f32 = Self::get_half_angle(self.radius, self.distance);

    [pitch - angle, pitch + angle]
  }

  /// Returns half the angle that a circle of `radius` fills `distance` away.
  fn get_half_angle(radius: f32, distance: f32) -> f32 {
    (radius / distance).min(1.0).asin()
  }
}

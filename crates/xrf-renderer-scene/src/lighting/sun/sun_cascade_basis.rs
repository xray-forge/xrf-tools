use xrf_math::glam::Vec3;

/// Axes of a cascade's square, as in the engine (`render_phase_sun.cpp`): `x` across the light, unless the light runs
/// along it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SunCascadeBasis {
  /// Axis across the light.
  pub right: Vec3,
  /// Axis across the light and `right`.
  pub up: Vec3,
  /// Direction the light travels in, normalized.
  pub light: Vec3,
  /// Inward normals of the square's four sides: along `right`, against it, along `up` and against it.
  pub sides: [Vec3; 4],
}

impl SunCascadeBasis {
  /// Creates the axes for light that travels along `direction`. A zero direction counts as straight down, so the axes
  /// stay finite.
  pub(crate) fn new(direction: Vec3) -> Self {
    let light: Vec3 = direction.try_normalize().unwrap_or(Vec3::NEG_Y);
    let mut right: Vec3 = Vec3::X;

    if right.dot(light).abs() > 0.99 {
      right = Vec3::Z;
    }

    let up: Vec3 = light.cross(right).normalize();

    right = up.cross(light).normalize();

    Self {
      right,
      up,
      light,
      sides: [right, -right, up, -up],
    }
  }
}

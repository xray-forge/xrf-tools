use xrf_math::glam::{Quat, Vec3};

/// One solid piece of an obstacle in the obstacle's own space, as X-Ray's shell elements are boxes, spheres and
/// cylinders: rotations are unit, sizes positive.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ObstaclePart {
  /// A box `2 * half_extents` across, centred on `center` and turned by `rotation`.
  Box {
    center: Vec3,
    rotation: Quat,
    half_extents: Vec3,
  },
  /// A ball of `radius` around `center`.
  Sphere { center: Vec3, radius: f32 },
  /// A cylinder of `radius` along its Y axis turned by `rotation`, `2 * half_height` long, centred on `center`.
  Cylinder {
    center: Vec3,
    rotation: Quat,
    half_height: f32,
    radius: f32,
  },
  /// A cylinder `2 * half_height` long capped by half balls of `radius`, along its Y axis turned by `rotation`,
  /// centred on `center`: a character's form.
  Capsule {
    center: Vec3,
    rotation: Quat,
    half_height: f32,
    radius: f32,
  },
}

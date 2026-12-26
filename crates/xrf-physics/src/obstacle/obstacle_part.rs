use xrf_math::glam::{Quat, Vec3};

/// Solid piece of an obstacle in the obstacle's own space, like the boxes, spheres and cylinders of X-Ray's shell
/// elements. Rotations are unit, sizes positive.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ObstaclePart {
  /// Box `2 * half_extents` across, centred on `center` and turned by `rotation`.
  Box {
    center: Vec3,
    rotation: Quat,
    half_extents: Vec3,
  },
  /// Ball of `radius` around `center`.
  Sphere { center: Vec3, radius: f32 },
  /// Cylinder of `radius` along its Y axis turned by `rotation`, `2 * half_height` long, centred on `center`.
  Cylinder {
    center: Vec3,
    rotation: Quat,
    half_height: f32,
    radius: f32,
  },
  /// Character's form: a cylinder `2 * half_height` long capped by half balls of `radius`, along its Y axis turned by
  /// `rotation` and centred on `center`.
  Capsule {
    center: Vec3,
    rotation: Quat,
    half_height: f32,
    radius: f32,
  },
}

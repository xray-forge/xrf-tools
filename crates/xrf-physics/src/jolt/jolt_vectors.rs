use xrf_math::glam;

/// Conversions between glam vectors and the engine's vectors.
pub(crate) struct JoltVectors;

impl JoltVectors {
  pub(crate) fn create_vector(value: glam::Vec3) -> oxijolt::Vec3 {
    oxijolt::Vec3::new(value.x, value.y, value.z)
  }

  pub(crate) fn create_position(value: glam::Vec3) -> oxijolt::RVec3 {
    oxijolt::RVec3::new(value.x, value.y, value.z)
  }

  pub(crate) fn create_rotation(value: glam::Quat) -> oxijolt::Quat {
    oxijolt::Quat::from_xyzw(value.x, value.y, value.z, value.w)
  }

  pub(crate) fn read_rotation(value: oxijolt::Quat) -> glam::Quat {
    glam::Quat::from_xyzw(value.x, value.y, value.z, value.w)
  }

  pub(crate) fn read_vector(value: oxijolt::Vec3) -> glam::Vec3 {
    glam::Vec3::new(value.x, value.y, value.z)
  }

  pub(crate) fn read_position(value: oxijolt::RVec3) -> glam::Vec3 {
    glam::Vec3::new(value.x, value.y, value.z)
  }
}

use xrf_math::glam::{Mat4, Vec3, Vec4};

/// Conversions between engine space and renderer space, which differ only in the sign of `z`.
pub struct EngineSpace;

impl EngineSpace {
  /// Matrix that negates `z`.
  const MIRROR: Mat4 = Mat4::from_diagonal(Vec4::new(1.0, 1.0, -1.0, 1.0));

  /// Converts a point or direction between engine and renderer space, in either direction.
  pub const fn mirror(vector: Vec3) -> Vec3 {
    Vec3::new(vector.x, vector.y, -vector.z)
  }

  /// Converts a transform between engine and renderer space, in either direction.
  pub fn mirror_transform(transform: Mat4) -> Mat4 {
    Self::MIRROR * transform * Self::MIRROR
  }
}

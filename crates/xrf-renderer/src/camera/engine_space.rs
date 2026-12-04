use xrf_math::glam::{Mat4, Vec3, Vec4};

/// The engine's space against the renderer's: the same but for `z`, which runs the other way.
pub struct EngineSpace;

impl EngineSpace {
  /// The mirror through `z` as a matrix.
  const MIRROR: Mat4 = Mat4::from_diagonal(Vec4::new(1.0, 1.0, -1.0, 1.0));

  /// A point or direction between engine and renderer space, either way: `z` the other way.
  pub const fn mirror(vector: Vec3) -> Vec3 {
    Vec3::new(vector.x, vector.y, -vector.z)
  }

  /// A transform between engine and renderer space, either way: what it places mirrored through `z` on both sides.
  pub fn mirror_transform(transform: Mat4) -> Mat4 {
    Self::MIRROR * transform * Self::MIRROR
  }
}

use xrf_math::glam::{DAffine3, DMat3, Quat, Vec3};
use xrf_math::{Quaternion, Vector3d};

/// Space of a written model: the renderer's, turned half a circle about Y.
///
/// X-Ray's models face +Z in a left-handed space, so in the renderer's right-handed one they face -Z. The front of a
/// glTF model is +Z.
pub(crate) struct ModelSpace;

impl ModelSpace {
  /// Takes a position or a direction out of X-Ray's own space, that of a model or of a bone.
  pub(crate) fn mirror_vector(vector: Vector3d) -> Vec3 {
    Vec3::new(0.0 - vector.x, vector.y, vector.z)
  }

  /// Takes a rotation of a motion out of X-Ray's own space. X-Ray's quaternion turns the other way round.
  pub(crate) fn mirror_rotation(rotation: Quaternion) -> Quat {
    Quat::from_xyzw(0.0 - rotation.x, rotation.y, rotation.z, rotation.w)
  }

  /// Turns a position or a direction of the renderer's space.
  pub(crate) fn turn_vector([x, y, z]: [f32; 3]) -> [f32; 3] {
    // Subtracted rather than negated, so that no zero gets a sign and equal vertices stay equal.
    [0.0 - x, y, 0.0 - z]
  }

  /// Turns a transform of the renderer's space.
  pub(crate) fn turn_transform(transform: DAffine3) -> DAffine3 {
    let turn: DAffine3 = DAffine3::from_mat3(DMat3::from_cols_array(&[-1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, -1.0]));

    turn * transform * turn
  }
}

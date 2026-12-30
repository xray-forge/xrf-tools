use xrf_math::Affine3d;
use xrf_math::glam::{DAffine3, DVec3};

/// Space of the game's models, a mirror image of glTF's along X: left-handed, and facing +Z as glTF's is.
pub(crate) struct GameSpace;

impl GameSpace {
  /// Takes a position or a direction out of glTF's space.
  pub(crate) fn mirror_vector(vector: DVec3) -> [f32; 3] {
    // Subtracted rather than negated, so that no zero gets a sign.
    [(0.0 - vector.x) as f32, vector.y as f32, vector.z as f32]
  }

  /// Takes a transform out of glTF's space, so that it does in the game's what it did there.
  pub(crate) fn mirror_transform(transform: &DAffine3) -> Affine3d {
    let [x, y, z]: [DVec3; 3] = [
      transform.matrix3.x_axis,
      transform.matrix3.y_axis,
      transform.matrix3.z_axis,
    ];

    Affine3d {
      // The mirror is on both sides of the transform, so it also turns the image of X round.
      x_axis: Self::mirror_vector(DVec3::ZERO - x).into(),
      y_axis: Self::mirror_vector(y).into(),
      z_axis: Self::mirror_vector(z).into(),
      translation: Self::mirror_vector(transform.translation).into(),
    }
  }
}

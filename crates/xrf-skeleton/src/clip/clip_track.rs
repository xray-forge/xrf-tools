use xrf_math::{Quaternion, Vector3d};

/// Keys of one bone in one clip, against its parent.
///
/// Each list has a key for every frame, or one key that holds. A bone that the clip does not move has neither rotations
/// nor translations.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClipTrack {
  /// Turns, in the sense of [`xrf_math::Affine3d::from_rotation`].
  pub rotations: Vec<Quaternion>,
  pub translations: Vec<Vector3d>,
  /// Scales along the bone's own axes, or none for a bone that keeps its size.
  pub scales: Vec<Vector3d>,
}

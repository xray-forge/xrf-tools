use xrf_math::glam::DAffine3;

/// Bone of a glTF model.
pub(crate) struct ModelBone<'a> {
  pub(crate) name: &'a str,
  /// Place of its parent in the list of bones, or `None` for a root.
  pub(crate) parent: Option<usize>,
  /// Transform from its own space to the scene's while no clip moves it.
  pub(crate) place: DAffine3,
  /// Rotation and translation of that place, which the game keeps.
  pub(crate) rest: DAffine3,
}

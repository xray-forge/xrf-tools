use xrf_math::{Quaternion, Vector3d};

/// Decoded animation of one bone within one motion.
#[derive(Clone, Debug, PartialEq)]
pub struct SkeletonBoneMotion {
  pub rotations: Vec<Quaternion>,
  pub translations: Vec<Vector3d>,
}

impl SkeletonBoneMotion {
  /// Returns the rotation at a frame, clamped to the last stored key.
  pub fn get_rotation(&self, frame: usize) -> Quaternion {
    self.rotations[frame.min(self.rotations.len().saturating_sub(1))]
  }

  /// Returns the translation at a frame, clamped to the last stored key.
  pub fn get_translation(&self, frame: usize) -> &Vector3d {
    &self.translations[frame.min(self.translations.len().saturating_sub(1))]
  }
}

use xrf_math::glam::Vec4;

/// Skin matrices of a pose, three rows per bone, with those of the last frame, from which motion is measured.
pub(crate) struct SkinRows {
  pub current: Vec<[Vec4; 3]>,
  pub previous: Vec<[Vec4; 3]>,
}

use xrf_math::glam::Vec4;

/// The skin matrices a pose draws with, three rows a bone, beside those of the frame before, which motion is measured
/// from.
pub(crate) struct SkinRows {
  pub current: Vec<[Vec4; 3]>,
  pub previous: Vec<[Vec4; 3]>,
}

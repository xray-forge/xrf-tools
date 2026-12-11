use xrf_math::glam::DVec3;

/// A point and where a placement should take it ([`LevelInstanceFit::of_pairs`]).
///
/// [`LevelInstanceFit::of_pairs`]: crate::instance::level_instance_fit::LevelInstanceFit::of_pairs
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LevelInstancePointPair {
  pub(crate) from: DVec3,
  pub(crate) to: DVec3,
}

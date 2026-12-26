use xrf_math::glam::DVec3;

/// Point of an object and the level point a placement should take it to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LevelInstancePointPair {
  pub(crate) from: DVec3,
  pub(crate) to: DVec3,
}

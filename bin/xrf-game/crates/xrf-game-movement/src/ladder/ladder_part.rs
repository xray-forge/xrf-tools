use xrf_math::glam::Vec3;

/// Part of a placement whose object is a ladder.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LadderPart {
  /// Half the sizes of its box along the object's own axes.
  pub half_size: Vec3,
}

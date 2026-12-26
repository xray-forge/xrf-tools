use xrf_math::glam::{Vec3, Vec3A};

use crate::tracer::xrlc::xrlc_child::XrlcChild;

/// One node of xrLC's ray model (`AABBNoLeafNode`): the box of every face below it and its two sides, the first
/// (`GetPos`) walked before the second (`GetNeg`).
///
/// The box is Opcode's centre and half extents converted back as in `ray_collider::_box_sse`. The single precision
/// rounding can end it just short of the faces it holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct XrlcNode {
  pub(crate) low: Vec3A,
  pub(crate) high: Vec3A,
  pub(crate) children: [XrlcChild; 2],
}

impl XrlcNode {
  /// Creates the node of the box from `low` to `high`, rounded as Opcode keeps it (`AABB::GetCenter`,
  /// `AABB::GetExtents`).
  pub(crate) fn new(low: Vec3, high: Vec3, children: [XrlcChild; 2]) -> Self {
    let center: Vec3A = Vec3A::from((high + low) * 0.5);
    let extents: Vec3A = Vec3A::from((high - low) * 0.5);

    Self {
      low: center - extents,
      high: center + extents,
      children,
    }
  }

  /// Returns the distance at which a ray's line enters the box, or `None` where the ray does not reach it, as
  /// `isect_sse` does lane for lane. The entry may lie behind the origin.
  ///
  /// A ray along a box's face gives `0 * inf` on that axis, which the SSE clamps to infinity, so the axis bounds
  /// nothing.
  pub(crate) fn get_entry(&self, origin: Vec3A, inverse: Vec3A) -> Option<f32> {
    let first: Vec3A = (self.low - origin) * inverse;
    let second: Vec3A = (self.high - origin) * inverse;
    let far: Vec3A = Self::max_ps(
      Self::min_ps(first, Vec3A::INFINITY),
      Self::min_ps(second, Vec3A::INFINITY),
    );
    let near: Vec3A = Self::min_ps(
      Self::max_ps(first, Vec3A::NEG_INFINITY),
      Self::max_ps(second, Vec3A::NEG_INFINITY),
    );
    // Folds the lanes as the shuffles do: `x` with `y`, then with `z`.
    let far: f32 = Self::min_ss(Self::min_ss(far.x, far.y), far.z);
    let near: f32 = Self::max_ss(Self::max_ss(near.x, near.y), near.z);

    (far >= 0.0 && far >= near).then_some(near)
  }

  /// Returns `first` where it is less, else `second`, as `_mm_min_ps`.
  fn min_ps(first: Vec3A, second: Vec3A) -> Vec3A {
    Vec3A::select(first.cmplt(second), first, second)
  }

  /// Returns `first` where it is greater, else `second`, as `_mm_max_ps`.
  fn max_ps(first: Vec3A, second: Vec3A) -> Vec3A {
    Vec3A::select(first.cmpgt(second), first, second)
  }

  /// Returns `_mm_min_ss` of the first lane.
  fn min_ss(first: f32, second: f32) -> f32 {
    if first < second { first } else { second }
  }

  /// Returns `_mm_max_ss` of the first lane.
  fn max_ss(first: f32, second: f32) -> f32 {
    if first > second { first } else { second }
  }
}

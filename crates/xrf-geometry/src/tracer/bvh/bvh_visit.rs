use crate::tracer::bvh::bvh8_child::Bvh8Child;

/// A child still to be walked.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BvhVisit {
  pub(crate) child: Bvh8Child,
  /// Distance along the ray at which it enters the child's box.
  pub(crate) entry: f32,
}

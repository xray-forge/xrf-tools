use crate::tracer::bvh::bvh8_child::Bvh8Child;

/// A child a ray's walk is still to come to.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BvhVisit {
  pub(crate) child: Bvh8Child,
  /// How far along the ray it enters the child's box.
  pub(crate) entry: f32,
}

use xrf_math::glam::Vec3;

use crate::ray::ray_group::RayGroup;

/// What a GPU batch reads of a plan of rays: its points' origins and its rays' groups.
pub(crate) trait RayGpuPlan {
  /// Where each point's rays start, lifted off its face, in the points' order.
  fn get_origins(&self) -> impl Iterator<Item = Vec3>;

  /// The plan's ray groups, its rays numbered in their order.
  fn get_groups(&self) -> &[RayGroup];

  /// How many rays the groups make.
  fn get_ray_count(&self) -> usize;
}

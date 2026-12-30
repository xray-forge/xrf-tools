use xrf_math::glam::Vec3;

use crate::ray::ray_group::RayGroup;

/// Plan of rays a GPU batch can take.
pub(crate) trait RayGpuPlan {
  /// Returns the ray origin of each point, lifted off its face.
  fn get_origins(&self) -> impl Iterator<Item = Vec3>;

  /// Returns the ray groups, whose rays are numbered in order.
  fn get_groups(&self) -> &[RayGroup];

  /// Returns the number of rays in all groups.
  fn get_ray_count(&self) -> usize;
}

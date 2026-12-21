use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::StaticLayout;

use crate::scene::static_scene::geometry::static_cluster_run::StaticClusterRun;

/// What a view draws back to front by its distance after the particles, as the engine sorts its blended objects
/// (`mapSorted`), rather than in the order a cull lists them: a spawned object whose model's surfaces are composited
/// over the frame, or a run of a level's strictly sorted translucent clusters.
pub(crate) struct StaticSortedPlace<'a> {
  /// Its bounding sphere in the world.
  pub sphere: Vec4,
  pub place: u32,
  /// The layout its clusters' vertices are in, whose program draws them.
  pub layout: StaticLayout,
  /// The runs of clusters its translucent parts are cut into, in their parts' order.
  pub clusters: &'a [StaticClusterRun],
}

impl StaticSortedPlace<'_> {
  pub(crate) fn get_distance(&self, eye: Vec3) -> f32 {
    self.sphere.truncate().distance(eye)
  }
}

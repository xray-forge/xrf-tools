use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::VertexLayout;

use crate::scene::static_scene::geometry::static_cluster_run::StaticClusterRun;

/// Something a view draws back to front after the particles, as the engine's `mapSorted` does: a spawned object with
/// translucent surfaces, or a run of strictly sorted clusters.
pub(crate) struct StaticSortedPlace<'a> {
  /// World bounding sphere.
  pub sphere: Vec4,
  pub place: u32,
  /// Vertex layout of its clusters.
  pub layout: VertexLayout,
  /// Runs of clusters of its translucent parts, in part order.
  pub clusters: &'a [StaticClusterRun],
}

impl StaticSortedPlace<'_> {
  pub(crate) fn get_distance(&self, eye: Vec3) -> f32 {
    self.sphere.truncate().distance(eye)
  }
}

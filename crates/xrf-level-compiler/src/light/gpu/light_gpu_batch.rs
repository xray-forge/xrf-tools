use std::ops::Range;

use crate::light::gpu::light_gpu_cluster::LightGpuCluster;
use crate::light::source::light_roles::LightRoles;
use crate::ray::gpu::ray_gpu_scene::RayGpuScene;

/// Clusters lit by one dispatch, over a run of the points being lit.
#[derive(Default)]
pub(crate) struct LightGpuBatch {
  /// The batch's points among those being lit; its clusters number theirs from its start.
  pub(crate) points: Range<usize>,
  pub(crate) clusters: Vec<LightGpuCluster>,
  /// Each cluster's lights, by their place among every role's lights in turn.
  pub(crate) cluster_lights: Vec<u32>,
  /// The most rays its points ask: one for each point and light of a cluster.
  ray_count: usize,
}

impl LightGpuBatch {
  /// Rays from which a batch is dispatched: milliseconds on a GPU that traces rays well, far within the seconds a
  /// driver gives a dispatch on one that does not.
  const FULL_RAYS: usize = 1 << 24;

  /// The batch holding nothing, its points from `first` of those being lit.
  pub(crate) fn starting_at(first: usize) -> Self {
    Self {
      points: first..first,
      ..Self::default()
    }
  }

  /// Adds the next `point_count` points as one cluster, reached by each role's lights of `reaching`.
  pub(crate) fn push(&mut self, point_count: usize, reaching: &LightRoles<Vec<u32>>) {
    let LightRoles { rgb, hemi, sun } = reaching;
    let first_light: usize = self.cluster_lights.len();

    self.clusters.push(LightGpuCluster {
      first_point: self.points.len() as u32,
      point_count: point_count as u32,
      first_light: first_light as u32,
      rgb_count: rgb.len() as u32,
      hemi_count: hemi.len() as u32,
      sun_count: sun.len() as u32,
      _pad: [0; 2],
    });
    self.cluster_lights.extend(rgb.iter().chain(hemi).chain(sun));
    self.points.end += point_count;
    self.ray_count += point_count * (self.cluster_lights.len() - first_light);
  }

  /// Whether the batch is to be dispatched before it takes another cluster.
  pub(crate) fn is_full(&self) -> bool {
    self.clusters.len() >= RayGpuScene::MOST_WORKGROUPS || self.ray_count >= Self::FULL_RAYS
  }
}

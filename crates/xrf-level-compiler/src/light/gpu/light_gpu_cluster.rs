/// Neighbouring points and the lights reaching them, lit by one workgroup; `Cluster` in `light_points.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct LightGpuCluster {
  pub(crate) first_point: u32,
  pub(crate) point_count: u32,
  /// Index of the first light in the batch: static lights come first, then the sky's, then the suns.
  pub(crate) first_light: u32,
  pub(crate) rgb_count: u32,
  pub(crate) hemi_count: u32,
  pub(crate) sun_count: u32,
  pub(crate) _pad: [u32; 2],
}

impl LightGpuCluster {
  /// Most points in a cluster, `CLUSTER_LANES` in the shader.
  pub(crate) const MOST_POINTS: usize = 256;
}

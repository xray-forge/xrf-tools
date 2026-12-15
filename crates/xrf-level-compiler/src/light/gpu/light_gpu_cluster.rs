/// Points lying close together and the lights reaching them, lit by one workgroup, as `light_points.wgsl` reads it
/// (`Cluster`).
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct LightGpuCluster {
  pub(crate) first_point: u32,
  pub(crate) point_count: u32,
  /// The first of its lights among the batch's: its static lights, then the sky's, then the suns.
  pub(crate) first_light: u32,
  pub(crate) rgb_count: u32,
  pub(crate) hemi_count: u32,
  pub(crate) sun_count: u32,
  pub(crate) _pad: [u32; 2],
}

impl LightGpuCluster {
  /// The most points a cluster holds, `CLUSTER_LANES` in the shader.
  pub(crate) const MOST_POINTS: usize = 256;
}

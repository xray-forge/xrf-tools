/// Rays of a corner node from one height, traced by one workgroup; `Group` in `cover_rays.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct AiCoverGpuGroup {
  /// Origin of the rays.
  pub(crate) origin: [f32; 3],
  /// Index of the first target in the batch.
  pub(crate) first_target: u32,
  /// Number of targets, 0 for a group padding the dispatch's last row.
  pub(crate) target_count: u32,
  /// Number of the first ray, where its transmittance is written; the others follow.
  pub(crate) first_ray: u32,
  pub(crate) _pad: [u32; 2],
}

impl AiCoverGpuGroup {
  /// Most rays in a group, `GROUP_LANES` in the shader.
  pub(crate) const MOST_RAYS: usize = 64;
}

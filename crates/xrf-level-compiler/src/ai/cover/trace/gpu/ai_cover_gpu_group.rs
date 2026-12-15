/// Some of a corner node's rays from one height, traced by one workgroup, as `cover_rays.wgsl` reads it (`Group`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct AiCoverGpuGroup {
  /// Where the rays leave the node.
  pub(crate) origin: [f32; 3],
  /// The first of its targets among the batch's.
  pub(crate) first_target: u32,
  /// None for a group filling up a dispatch's last row.
  pub(crate) target_count: u32,
  /// Where its first ray's transmittance goes, the others' after it.
  pub(crate) first_ray: u32,
  pub(crate) _pad: [u32; 2],
}

impl AiCoverGpuGroup {
  /// The most rays a group holds, `GROUP_LANES` in the shader.
  pub(crate) const MOST_RAYS: usize = 64;
}

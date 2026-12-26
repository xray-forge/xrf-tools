/// Number of packets and single rays in a batch, and the bits of its rules; `Batch` in the shader.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct RayGpuBatchSize {
  pub(crate) packets: u32,
  pub(crate) singles: u32,
  pub(crate) rules: u32,
  _pad: u32,
}

impl RayGpuBatchSize {
  pub(crate) fn new(packets: u32, singles: u32, rules: u32) -> Self {
    Self {
      packets,
      singles,
      rules,
      _pad: 0,
    }
  }
}

use std::path::Path;

use crate::device::render_gpu::RenderGpu;

/// What a [`crate::RayQueryDevice`] is started with: DXC's `dxcompiler.dll`, which lets it trace on D3D12, the GPU to
/// trace on (the high-performance one without it), and the instance flags.
#[derive(Clone, Copy, Debug)]
pub struct RayQueryDeviceDescriptor<'a> {
  pub dxc: Option<&'a Path>,
  pub gpu: Option<RenderGpu>,
  /// [`crate::GpuInstanceFlags::read`] for a tool, [`crate::GpuInstanceFlags::read_for_tests`] for a test.
  pub flags: wgpu::InstanceFlags,
}

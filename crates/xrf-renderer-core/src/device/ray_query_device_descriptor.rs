use std::path::Path;

use crate::device::render_gpu::RenderGpu;

/// Options of a [`crate::RayQueryDevice`]: the path of DXC's `dxcompiler.dll`, which enables D3D12, the GPU to trace
/// on, by default the high-performance one, and the instance flags.
#[derive(Clone, Copy, Debug)]
pub struct RayQueryDeviceDescriptor<'a> {
  pub dxc: Option<&'a Path>,
  pub gpu: Option<RenderGpu>,
  /// [`crate::GpuInstanceFlags::read`] for a tool, [`crate::GpuInstanceFlags::read_for_tests`] for a test.
  pub flags: wgpu::InstanceFlags,
}

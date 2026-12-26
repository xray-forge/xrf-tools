use crate::device::render_gpu::RenderGpu;

/// Chooses an adapter: the hardware adapter a setting names when it can do the work, or the one the instance picks.
///
/// Callers warn, then take the automatic adapter, when the named GPU is refused.
pub struct GpuAdapters;

impl GpuAdapters {
  /// Finds the hardware adapter of `backends` that runs on `gpu` and that `accepts` takes.
  pub fn find(
    instance: &wgpu::Instance,
    backends: wgpu::Backends,
    gpu: RenderGpu,
    accepts: impl Fn(&wgpu::Adapter) -> bool,
  ) -> Option<wgpu::Adapter> {
    pollster::block_on(instance.enumerate_adapters(backends))
      .into_iter()
      .find(|adapter| {
        let info: wgpu::AdapterInfo = adapter.get_info();

        info.device_type != wgpu::DeviceType::Cpu && RenderGpu::of(&info) == gpu && accepts(adapter)
      })
  }

  /// Requests the adapter `instance` picks: the high-performance one, or the software one when `is_software`.
  ///
  /// # Errors
  ///
  /// Returns wgpu's error when the instance has no such adapter.
  pub fn request_automatic(
    instance: &wgpu::Instance,
    is_software: bool,
  ) -> Result<wgpu::Adapter, wgpu::RequestAdapterError> {
    pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
      power_preference: wgpu::PowerPreference::HighPerformance,
      compatible_surface: None,
      force_fallback_adapter: is_software,
      apply_limit_buckets: false,
    }))
  }
}

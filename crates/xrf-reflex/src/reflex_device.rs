use crate::reflex_latency_report::ReflexLatencyReport;
use crate::reflex_marker::ReflexMarker;
use crate::reflex_sleep_mode::ReflexSleepMode;

/// Reflex as one graphics API exposes it.
///
/// `surface` is the low-latency window's. Vulkan keeps the pacing of each swapchain apart, D3D12 paces the whole device.
pub(crate) trait ReflexDevice {
  fn set_sleep_mode(&mut self, surface: Option<&wgpu::Surface<'_>>, mode: ReflexSleepMode) -> Result<(), String>;

  fn sleep(&mut self, surface: Option<&wgpu::Surface<'_>>) -> Result<(), String>;

  fn set_marker(&mut self, surface: Option<&wgpu::Surface<'_>>, frame: u64, marker: ReflexMarker)
  -> Result<(), String>;

  fn get_latency(&self, surface: Option<&wgpu::Surface<'_>>) -> Option<ReflexLatencyReport>;
}

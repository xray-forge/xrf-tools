#[cfg(not(target_vendor = "apple"))]
use std::ffi::CStr;

#[cfg(windows)]
use crate::nvapi::nvapi_reflex::NvapiReflex;
use crate::reflex_device::ReflexDevice;
use crate::reflex_latency_report::ReflexLatencyReport;
use crate::reflex_marker::ReflexMarker;
use crate::reflex_sleep_mode::ReflexSleepMode;
#[cfg(not(target_vendor = "apple"))]
use crate::vulkan::vulkan_reflex::VulkanReflex;

/// NVIDIA Reflex on one device: sleep mode, per-frame sleep, markers and latency report. It runs through the driver's
/// NVAPI on D3D12 and through `VK_NV_low_latency2` on Vulkan.
///
/// Make every call on the render thread, with the surface of the low-latency window.
pub struct Reflex {
  device: Box<dyn ReflexDevice>,
}

impl Reflex {
  /// Returns the extensions a Vulkan device must be opened with for Reflex, which run only all together.
  #[cfg(not(target_vendor = "apple"))]
  pub fn list_vulkan_extensions() -> &'static [&'static CStr] {
    &VulkanReflex::EXTENSIONS
  }

  /// Starts Reflex on `device`.
  ///
  /// # Errors
  ///
  /// Returns the reason when the device draws through neither D3D12 nor Vulkan, or its driver lacks Reflex.
  pub fn start(device: &wgpu::Device) -> Result<Self, String> {
    #[cfg(windows)]
    if let Some(started) = NvapiReflex::start(device) {
      return Ok(Self {
        device: Box::new(started?),
      });
    }

    #[cfg(not(target_vendor = "apple"))]
    if let Some(started) = VulkanReflex::start(device) {
      return Ok(Self {
        device: Box::new(started?),
      });
    }

    let _ = device;

    Err(String::from("Reflex runs on D3D12 and Vulkan alone"))
  }

  /// Configures `surface` as `configuration` says, its swapchain fit for Reflex where the API asks for that when it is
  /// created. The new swapchain has no sleep mode yet.
  pub fn configure(device: &wgpu::Device, surface: &wgpu::Surface<'_>, configuration: &wgpu::SurfaceConfiguration) {
    #[cfg(not(target_vendor = "apple"))]
    if VulkanReflex::configure(device, surface, configuration) {
      return;
    }

    surface.configure(device, configuration);
  }

  /// Sets the driver's frame pacing, from the next frame on.
  ///
  /// NVIDIA asks to call it only when the mode changes, not every frame. Vulkan needs it again for each swapchain that
  /// `configure` made.
  pub fn set_sleep_mode(&mut self, surface: Option<&wgpu::Surface<'_>>, mode: ReflexSleepMode) -> Result<(), String> {
    self.device.set_sleep_mode(surface, mode)
  }

  /// Blocks until the driver wants the frame to start; call it once at the start of each frame, before reading input.
  pub fn sleep(&mut self, surface: Option<&wgpu::Surface<'_>>) -> Result<(), String> {
    self.device.sleep(surface)
  }

  /// Reports to the driver that frame `frame` reached `marker`; frame numbers must strictly increase. Mark the present
  /// only of a frame that presents, since a sleep waits for one.
  pub fn set_marker(
    &mut self,
    surface: Option<&wgpu::Surface<'_>>,
    frame: u64,
    marker: ReflexMarker,
  ) -> Result<(), String> {
    self.device.set_marker(surface, frame, marker)
  }

  /// Returns the driver's latency report of recent frames, or `None` when it has no complete frame or gives no report.
  pub fn get_latency(&self, surface: Option<&wgpu::Surface<'_>>) -> Option<ReflexLatencyReport> {
    self.device.get_latency(surface)
  }
}

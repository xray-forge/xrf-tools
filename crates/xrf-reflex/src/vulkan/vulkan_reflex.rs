#![expect(
  unsafe_code,
  reason = "calls VK_NV_low_latency2 on wgpu's raw Vulkan device and swapchain"
)]

use std::ffi::CStr;

use ash::{khr, nv, vk};

use crate::reflex_device::ReflexDevice;
use crate::reflex_latency_report::ReflexLatencyReport;
use crate::reflex_marker::ReflexMarker;
use crate::reflex_sleep_mode::ReflexSleepMode;

/// Reflex on a Vulkan device through `VK_NV_low_latency2`, which paces each swapchain apart.
///
/// A surface without a swapchain is not paced, and the calls for it do nothing.
pub(crate) struct VulkanReflex {
  /// Low latency functions of the device.
  low_latency: nv::low_latency2::Device,
  raw: ash::Device,
  /// Timeline semaphore the driver signals when a frame should start, and the value it was last asked for.
  wake: vk::Semaphore,
  wake_value: u64,
  /// Whether a frame was presented since the last sleep.
  is_presented: bool,
  /// Number of the last sleeps in a row whose wake came too late.
  late_wakes: u32,
  /// Device that owns the raw handles above.
  _device: wgpu::Device,
}

impl VulkanReflex {
  /// Extensions the device must be opened with, the first of which the second depends on.
  pub(crate) const EXTENSIONS: [&'static CStr; 2] = [khr::present_id::NAME, nv::low_latency2::NAME];
  /// Longest wait for the driver's wake, far beyond any it asks for.
  const LONGEST_SLEEP_NS: u64 = 500_000_000;
  /// Late wakes in a row that one long frame may cause; after more, the driver is taken not to wake at all.
  const MOST_LATE_WAKES: u32 = 3;

  /// Starts Reflex on `device`, or returns `None` when it is not a Vulkan one.
  pub(crate) fn start(device: &wgpu::Device) -> Option<Result<Self, String>> {
    // SAFETY: the raw device is only used through the handles kept below, and wgpu's own state is untouched.
    let hal = unsafe { device.as_hal::<wgpu::hal::api::Vulkan>() }?;

    if !Self::is_supported(&hal) {
      return Some(Err(String::from("the Vulkan driver lacks VK_NV_low_latency2")));
    }

    let raw: ash::Device = hal.raw_device().clone();
    let mut timeline: vk::SemaphoreTypeCreateInfo<'_> =
      vk::SemaphoreTypeCreateInfo::default().semaphore_type(vk::SemaphoreType::TIMELINE);
    // SAFETY: the device is live, and Vulkan 1.2, which the extension needs, has timeline semaphores.
    let wake: Result<vk::Semaphore, String> =
      unsafe { raw.create_semaphore(&vk::SemaphoreCreateInfo::default().push_next(&mut timeline), None) }
        .map_err(|error| format!("vkCreateSemaphore failed: {error}"));

    Some(wake.map(|wake| Self {
      low_latency: nv::low_latency2::Device::new(hal.shared_instance().raw_instance(), &raw),
      raw,
      wake,
      wake_value: 0,
      is_presented: false,
      late_wakes: 0,
      _device: device.clone(),
    }))
  }

  /// Configures `surface` with a swapchain that allows low latency, and returns whether it did: not on a device without
  /// the extension or on another API.
  pub(crate) fn configure(
    device: &wgpu::Device,
    surface: &wgpu::Surface<'_>,
    configuration: &wgpu::SurfaceConfiguration,
  ) -> bool {
    // SAFETY: only the device's extensions are read.
    if !unsafe { device.as_hal::<wgpu::hal::api::Vulkan>() }.is_some_and(|hal| Self::is_supported(&hal)) {
      return false;
    }

    let mut latency: vk::SwapchainLatencyCreateInfoNV<'_> =
      vk::SwapchainLatencyCreateInfoNV::default().latency_mode_enable(true);

    // SAFETY: the raw surface is only given the struct below.
    let is_chained: bool = unsafe { surface.as_hal::<wgpu::hal::api::Vulkan>() }.is_some_and(|hal| {
      // SAFETY: the device has the struct's extension, and the struct outlives the configuration below that reads it. If
      // that one fails before it does, the next to read it is again one made here, which sets its own struct first.
      unsafe { hal.set_next_swapchain_create_chain((&raw mut latency).cast()) };

      true
    });

    if is_chained {
      surface.configure(device, configuration);
    }

    is_chained
  }

  /// Returns whether `device` was opened with the extension.
  fn is_supported(device: &wgpu::hal::vulkan::Device) -> bool {
    device.enabled_device_extensions().contains(&nv::low_latency2::NAME)
  }

  /// Returns the current swapchain of `surface`, or `None` while it has none.
  fn get_swapchain(surface: Option<&wgpu::Surface<'_>>) -> Option<vk::SwapchainKHR> {
    // SAFETY: only the handle is read.
    unsafe { surface?.as_hal::<wgpu::hal::api::Vulkan>() }?.raw_native_swapchain()
  }

  /// Returns the driver's number of `marker`, which Vulkan and NVAPI share.
  fn get_marker(marker: ReflexMarker) -> vk::LatencyMarkerNV {
    vk::LatencyMarkerNV::from_raw(marker as i32)
  }
}

impl ReflexDevice for VulkanReflex {
  fn set_sleep_mode(&mut self, surface: Option<&wgpu::Surface<'_>>, mode: ReflexSleepMode) -> Result<(), String> {
    let Some(swapchain) = Self::get_swapchain(surface) else {
      return Ok(());
    };
    let info: vk::LatencySleepModeInfoNV<'_> = vk::LatencySleepModeInfoNV::default()
      .low_latency_mode(mode.is_low_latency)
      .low_latency_boost(mode.is_boost)
      // The driver's frame rate limit stays off, because the application limits frames itself.
      .minimum_interval_us(0);

    // SAFETY: the swapchain is the surface's current one, used on the render thread alone.
    unsafe { self.low_latency.set_latency_sleep_mode(swapchain, Some(&info)) }
      .map_err(|error| format!("vkSetLatencySleepModeNV failed: {error}"))
  }

  fn sleep(&mut self, surface: Option<&wgpu::Surface<'_>>) -> Result<(), String> {
    let Some(swapchain) = Self::get_swapchain(surface) else {
      return Ok(());
    };

    // The driver wakes one frame a present, and may never wake a second.
    if !std::mem::take(&mut self.is_presented) {
      return Ok(());
    }

    self.wake_value += 1;

    let (wakes, values) = ([self.wake], [self.wake_value]);
    let sleep: vk::LatencySleepInfoNV<'_> = vk::LatencySleepInfoNV::default()
      .signal_semaphore(self.wake)
      .value(self.wake_value);
    let wait: vk::SemaphoreWaitInfo<'_> = vk::SemaphoreWaitInfo::default().semaphores(&wakes).values(&values);

    // SAFETY: the swapchain is the surface's current one, used on the render thread alone, and the semaphore is a live
    // timeline one that only grows.
    unsafe { self.low_latency.latency_sleep(swapchain, &sleep) }
      .map_err(|error| format!("vkLatencySleepNV failed: {error}"))?;

    // SAFETY: the semaphore is live.
    match unsafe { self.raw.wait_semaphores(&wait, Self::LONGEST_SLEEP_NS) } {
      Ok(()) => self.late_wakes = 0,
      Err(vk::Result::TIMEOUT) if self.late_wakes < Self::MOST_LATE_WAKES => self.late_wakes += 1,
      Err(error) => return Err(format!("the driver's wake never came: {error}")),
    }

    Ok(())
  }

  fn set_marker(
    &mut self,
    surface: Option<&wgpu::Surface<'_>>,
    frame: u64,
    marker: ReflexMarker,
  ) -> Result<(), String> {
    self.is_presented |= marker == ReflexMarker::PresentEnd;

    if let Some(swapchain) = Self::get_swapchain(surface) {
      let info: vk::SetLatencyMarkerInfoNV<'_> = vk::SetLatencyMarkerInfoNV::default()
        .present_id(frame)
        .marker(Self::get_marker(marker));

      // SAFETY: the swapchain is the surface's current one, used on the render thread alone.
      unsafe { self.low_latency.set_latency_marker(swapchain, &info) };
    }

    Ok(())
  }

  fn get_latency(&self, surface: Option<&wgpu::Surface<'_>>) -> Option<ReflexLatencyReport> {
    let swapchain: vk::SwapchainKHR = Self::get_swapchain(surface)?;
    let mut count: vk::GetLatencyMarkerInfoNV<'_> = vk::GetLatencyMarkerInfoNV::default();

    // SAFETY: the swapchain is the surface's current one, used on the render thread alone; without room for timings the
    // driver only counts them.
    unsafe { self.low_latency.get_latency_timings(swapchain, &mut count) };

    let mut timings: Vec<vk::LatencyTimingsFrameReportNV<'_>> =
      vec![vk::LatencyTimingsFrameReportNV::default(); count.timing_count as usize];
    let mut info: vk::GetLatencyMarkerInfoNV<'_> = vk::GetLatencyMarkerInfoNV::default().timings(&mut timings);

    // SAFETY: as above, and the driver writes no more timings than there is room for.
    unsafe { self.low_latency.get_latency_timings(swapchain, &mut info) };

    ReflexLatencyReport::of_spans(
      timings
        .iter()
        .filter(|it| it.present_id != 0)
        .map(|it| (it.sim_start_time_us, it.gpu_render_end_time_us)),
    )
  }
}

impl Drop for VulkanReflex {
  fn drop(&mut self) {
    // SAFETY: the semaphore is live.
    let woken: Result<u64, vk::Result> = unsafe { self.raw.get_semaphore_counter_value(self.wake) };

    // One the driver may still signal is left to the end of the device.
    if woken.is_ok_and(|value| value < self.wake_value) {
      return;
    }

    // SAFETY: the driver signalled the last value it was asked for, or the device is lost, so nothing uses the
    // semaphore any more. The device itself still stands.
    unsafe { self.raw.destroy_semaphore(self.wake, None) };
  }
}

#![expect(unsafe_code, reason = "reads the extensions of wgpu's raw Vulkan device")]

use std::ffi::CStr;

use xrf_testing::TestSkip;

use crate::device::{GpuAdapters, GpuInstances, VulkanDevices};

const PRESENT_ID: &CStr = c"VK_KHR_present_id";
const PRESENT_WAIT: &CStr = c"VK_KHR_present_wait";

/// Returns the automatic Vulkan GPU's adapter, if there is one.
fn request_vulkan_adapter() -> Option<wgpu::Adapter> {
  let mut descriptor: wgpu::InstanceDescriptor = wgpu::InstanceDescriptor::new_without_display_handle();

  descriptor.backends = wgpu::Backends::VULKAN;

  let instance: wgpu::Instance = GpuInstances::create(|| wgpu::Instance::new(descriptor));

  GpuAdapters::request_automatic(&instance, false).ok()
}

#[test]
fn opens_with_each_group_of_extensions_the_adapter_has_whole() {
  let Some(adapter) = request_vulkan_adapter() else {
    return TestSkip::report(format_args!("no Vulkan GPU"));
  };
  // SAFETY: only the adapter's extensions are read.
  let has_both: bool = unsafe { adapter.as_hal::<wgpu::hal::api::Vulkan>() }.is_some_and(|hal| {
    let capabilities = hal.physical_device_capabilities();

    capabilities.supports_extension(PRESENT_ID) && capabilities.supports_extension(PRESENT_WAIT)
  });

  if !has_both {
    return TestSkip::report(format_args!("a Vulkan GPU without the extensions to ask for"));
  }

  let (device, _queue) = VulkanDevices::open(
    &adapter,
    &wgpu::DeviceDescriptor::default(),
    &[&[PRESENT_ID], &[PRESENT_WAIT, c"VK_XRF_missing"]],
  )
  .unwrap();
  // SAFETY: only the device's extensions are read.
  let hal = unsafe { device.as_hal::<wgpu::hal::api::Vulkan>() }.unwrap();

  assert!(hal.enabled_device_extensions().contains(&PRESENT_ID));
  assert!(!hal.enabled_device_extensions().contains(&PRESENT_WAIT));
}

#[test]
fn refuses_a_limit_the_adapter_lacks() {
  let Some(adapter) = request_vulkan_adapter() else {
    return TestSkip::report(format_args!("no Vulkan GPU"));
  };
  let descriptor: wgpu::DeviceDescriptor<'_> = wgpu::DeviceDescriptor {
    required_limits: wgpu::Limits {
      max_texture_dimension_2d: u32::MAX,
      ..Default::default()
    },
    ..Default::default()
  };

  assert!(VulkanDevices::open(&adapter, &descriptor, &[]).is_err());
}

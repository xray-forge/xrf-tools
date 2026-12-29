#![expect(
  unsafe_code,
  reason = "opens a Vulkan device through wgpu-hal, the one way to name its extensions"
)]

use std::ffi::CStr;

use xrf_error::{XrfError, XrfResult};

/// Opens Vulkan devices with extensions beyond those wgpu asks for.
pub struct VulkanDevices;

impl VulkanDevices {
  /// Queue family wgpu opens its own devices on; it draws on every adapter wgpu exposes.
  const QUEUE_FAMILY: u32 = 0;

  /// Opens a device on `adapter` with each group of `extensions` that the adapter has whole.
  ///
  /// The code that needs a group finds out from the device, by wgpu-hal's `enabled_device_extensions`.
  ///
  /// # Errors
  ///
  /// Returns an error when `adapter` is not a Vulkan one or lacks a feature or limit the descriptor requires, or the
  /// driver does not open the device.
  pub fn open(
    adapter: &wgpu::Adapter,
    descriptor: &wgpu::DeviceDescriptor<'_>,
    extensions: &[&[&'static CStr]],
  ) -> XrfResult<(wgpu::Device, wgpu::Queue)> {
    // wgpu checks these when it opens a device itself, which the raw one below goes around.
    if !adapter.features().contains(descriptor.required_features)
      || !descriptor.required_limits.check_limits(&adapter.limits())
    {
      return Err(XrfError::unsupported(String::from(
        "the adapter lacks a feature or limit the device requires",
      )));
    }

    // SAFETY: the raw adapter is used only to open a device for wgpu to adopt below.
    let hal = unsafe { adapter.as_hal::<wgpu::hal::api::Vulkan>() }
      .ok_or_else(|| XrfError::internal(String::from("the adapter is not a Vulkan one")))?;
    let capabilities = hal.physical_device_capabilities();
    let supported = extensions
      .iter()
      .filter(|group| group.iter().all(|name| capabilities.supports_extension(name)))
      .flat_map(|group| group.iter().copied());
    // SAFETY: the adapter has the descriptor's features and limits, checked above, and the callback only adds
    // extensions the adapter has.
    let opened = unsafe {
      hal.open_with_callback(
        descriptor.required_features,
        &descriptor.required_limits,
        &descriptor.memory_hints,
        Self::QUEUE_FAMILY,
        Some(Box::new(|args| {
          for name in supported {
            if !args.extensions.contains(&name) {
              args.extensions.push(name);
            }
          }
        })),
      )
    }
    .map_err(|error| XrfError::internal(error.to_string()))?;

    // SAFETY: `opened` is the device just opened on this adapter with `descriptor`, handed whole to wgpu.
    unsafe { adapter.create_device_from_hal::<wgpu::hal::api::Vulkan>(opened, descriptor) }
      .map_err(|error| XrfError::internal(error.to_string()))
  }
}

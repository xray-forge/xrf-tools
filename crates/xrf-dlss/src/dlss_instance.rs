#![cfg_attr(
  xrf_dlss_sdk,
  expect(
    unsafe_code,
    reason = "creates the Vulkan instance NGX needs through wgpu-hal, and reads its devices' extensions"
  )
)]

use std::ffi::CStr;
use std::path::Path;

#[cfg(xrf_dlss_sdk)]
use crate::dlss::Dlss;
use crate::dlss_task::DlssTask;
#[cfg(xrf_dlss_sdk)]
use crate::ngx::backend::ngx_vulkan_extensions::NgxVulkanExtensions;
#[cfg(xrf_dlss_sdk)]
use crate::ngx::ngx_application::NgxApplication;

/// wgpu instance on whose devices DLSS starts when the build includes it.
///
/// On Vulkan the instance gets the extensions NGX needs, and its devices must be opened with those of
/// `list_device_extensions`. On D3D12 NGX starts only on an NVIDIA GPU.
pub struct DlssInstance {
  pub instance: wgpu::Instance,
  /// Application as NGX identifies it, or `None` when DLSS was not requested or Vulkan lacks NGX's instance extensions.
  #[cfg(xrf_dlss_sdk)]
  application: Option<NgxApplication>,
}

impl DlssInstance {
  /// NVIDIA's PCI vendor ID, the only vendor whose GPUs run NGX.
  #[cfg(xrf_dlss_sdk)]
  const NVIDIA: u32 = 0x10de;

  /// Creates an instance of `descriptor`'s backends, prepared for DLSS when `is_upscaled` and the only backend is
  /// Vulkan or D3D12.
  ///
  /// `runtime` is the directory the application ships NGX's runtime libraries in. When NGX's Vulkan instance cannot be
  /// created, the instance is a plain one, with a warning.
  pub fn new(descriptor: wgpu::InstanceDescriptor, is_upscaled: bool, runtime: Option<&Path>) -> Self {
    #[cfg(xrf_dlss_sdk)]
    if is_upscaled && descriptor.backends == wgpu::Backends::VULKAN {
      match Self::hook(&descriptor, NgxApplication::new(runtime)) {
        Ok(instance) => return instance,
        Err(error) => log::warn!("DLSS is unavailable, its Vulkan instance failing: {error}"),
      }
    }

    #[cfg(all(xrf_dlss_sdk, windows))]
    if is_upscaled && descriptor.backends == wgpu::Backends::DX12 {
      return Self {
        instance: wgpu::Instance::new(descriptor),
        application: Some(NgxApplication::new(runtime)),
      };
    }

    #[cfg(not(xrf_dlss_sdk))]
    let _ = (is_upscaled, runtime);

    Self {
      instance: wgpu::Instance::new(descriptor),
      #[cfg(xrf_dlss_sdk)]
      application: None,
    }
  }

  /// Returns the extensions a Vulkan device on `adapter` must be opened with for DLSS, or none where it cannot run.
  pub fn list_device_extensions(&self, adapter: &wgpu::Adapter) -> Vec<&'static CStr> {
    #[cfg(xrf_dlss_sdk)]
    if let Some(application) = &self.application
      // SAFETY: only the adapter's extensions are read.
      && let Some(hal) = unsafe { adapter.as_hal::<wgpu::hal::api::Vulkan>() }
    {
      return NgxVulkanExtensions::list_supported(application, &hal).unwrap_or_else(|error| {
        log::warn!("DLSS is unavailable: {error}");

        Vec::new()
      });
    }

    let _ = adapter;

    Vec::new()
  }

  /// Starts DLSS on its own thread where `device`, opened on this instance's `adapter`, supports it.
  pub fn start(&self, adapter: &wgpu::Adapter, device: &wgpu::Device, queue: &wgpu::Queue) -> DlssTask {
    #[cfg(xrf_dlss_sdk)]
    if let Some(application) = &self.application
      && Self::is_supported(application, adapter, device)
    {
      let (application, adapter, device, queue) = (application.clone(), adapter.clone(), device.clone(), queue.clone());

      return DlssTask::launch(move || Dlss::start(&application, &adapter, (&device, &queue)));
    }

    let _ = (adapter, device, queue);

    DlssTask::none()
  }

  /// Returns whether NGX can start on `device`: a Vulkan one with its extensions, or an NVIDIA GPU's on D3D12.
  #[cfg(xrf_dlss_sdk)]
  fn is_supported(application: &NgxApplication, adapter: &wgpu::Adapter, device: &wgpu::Device) -> bool {
    // SAFETY: only the adapter's and the device's extensions are read.
    let vulkan = unsafe {
      adapter
        .as_hal::<wgpu::hal::api::Vulkan>()
        .zip(device.as_hal::<wgpu::hal::api::Vulkan>())
    };

    match vulkan {
      Some((adapter, device)) => NgxVulkanExtensions::has_enabled(application, &adapter, &device),
      None => adapter.get_info().vendor == Self::NVIDIA,
    }
  }

  /// Creates a Vulkan instance with NGX's instance extensions, or without DLSS when the loader lacks them.
  #[cfg(xrf_dlss_sdk)]
  fn hook(descriptor: &wgpu::InstanceDescriptor, application: NgxApplication) -> xrf_error::XrfResult<Self> {
    let mut is_supported: xrf_error::XrfResult<bool> = Ok(false);
    // SAFETY: the descriptor is wgpu's own for this instance, and the callback only adds extension names.
    let raw = unsafe {
      wgpu::hal::vulkan::Instance::init_with_callback(
        &wgpu::hal::InstanceDescriptor {
          name: "wgpu",
          flags: descriptor.flags,
          memory_budget_thresholds: descriptor.memory_budget_thresholds,
          backend_options: descriptor.backend_options.clone(),
          telemetry: None,
          display: None,
        },
        Some(Box::new(|mut args| {
          is_supported = NgxVulkanExtensions::add_to_instance(&application, &mut args);
        })),
      )
    }
    .map_err(|error| xrf_error::XrfError::internal(error.to_string()))?;
    let is_supported: bool = is_supported?;

    Ok(Self {
      // SAFETY: `raw` is the hal instance just made, handed whole to wgpu, which owns it from here.
      instance: unsafe { wgpu::Instance::from_hal::<wgpu::hal::api::Vulkan>(raw) },
      application: is_supported.then_some(application),
    })
  }
}

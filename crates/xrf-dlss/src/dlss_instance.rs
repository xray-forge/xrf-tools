#![cfg_attr(
  not(target_vendor = "apple"),
  expect(
    unsafe_code,
    reason = "opens the Vulkan instance and device with more extensions than wgpu asks for"
  )
)]

use std::ffi::CStr;
use std::path::Path;

#[cfg(not(target_vendor = "apple"))]
use wgpu::hal::vulkan::CreateDeviceCallbackArgs;

#[cfg(xrf_dlss_sdk)]
use crate::dlss::Dlss;
use crate::dlss_task::DlssTask;
#[cfg(xrf_dlss_sdk)]
use crate::ngx::backend::ngx_vulkan_extensions::NgxVulkanExtensions;
#[cfg(xrf_dlss_sdk)]
use crate::ngx::ngx_application::NgxApplication;

/// wgpu instance that starts its devices with DLSS when the build includes it.
///
/// On Vulkan the instance and its devices get the extensions NGX needs. On D3D12 NGX starts only on an NVIDIA GPU.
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

  /// Starts a device on `adapter`, which must belong to this instance, and starts DLSS on it where supported.
  ///
  /// A Vulkan device also gets the `extensions` when its adapter has them all.
  ///
  /// Returns the device while DLSS still starts on its own thread.
  ///
  /// # Errors
  ///
  /// Returns wgpu's error when the device cannot be created.
  pub fn request_device(
    &self,
    adapter: &wgpu::Adapter,
    descriptor: &wgpu::DeviceDescriptor<'_>,
    extensions: &[&'static CStr],
  ) -> Result<(wgpu::Device, wgpu::Queue, DlssTask), wgpu::RequestDeviceError> {
    #[cfg(xrf_dlss_sdk)]
    if let Some(application) = &self.application
      && adapter.get_info().backend == wgpu::Backend::Dx12
    {
      let (device, queue) = pollster::block_on(adapter.request_device(descriptor))?;
      let dlss: DlssTask = if adapter.get_info().vendor == Self::NVIDIA {
        Self::launch(application, adapter, (&device, &queue))
      } else {
        DlssTask::none()
      };

      return Ok((device, queue, dlss));
    }

    #[cfg(xrf_dlss_sdk)]
    if let Some(application) = &self.application {
      match Self::open_upscaled(application, adapter, descriptor, extensions) {
        Ok((device, queue, is_supported)) => {
          let dlss: DlssTask = if is_supported {
            Self::launch(application, adapter, (&device, &queue))
          } else {
            DlssTask::none()
          };

          return Ok((device, queue, dlss));
        }
        Err(error) => log::warn!("DLSS is unavailable, its Vulkan device failing: {error}"),
      }
    }

    #[cfg(not(target_vendor = "apple"))]
    if adapter.get_info().backend == wgpu::Backend::Vulkan {
      match Self::open(adapter, descriptor, |args, hal| {
        Self::add_extensions(args, hal, extensions);
      }) {
        Ok((device, queue)) => return Ok((device, queue, DlssTask::none())),
        Err(error) => log::warn!("The Vulkan device opens without its extra extensions: {error}"),
      }
    }

    let _ = extensions;
    let (device, queue) = pollster::block_on(adapter.request_device(descriptor))?;

    Ok((device, queue, DlssTask::none()))
  }

  /// Starts DLSS on `device` on its own thread.
  #[cfg(xrf_dlss_sdk)]
  fn launch(
    application: &NgxApplication,
    adapter: &wgpu::Adapter,
    (device, queue): (&wgpu::Device, &wgpu::Queue),
  ) -> DlssTask {
    let (application, adapter, device, queue) = (application.clone(), adapter.clone(), device.clone(), queue.clone());

    DlssTask::launch(move || Dlss::start(&application, &adapter, (&device, &queue)))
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

  /// Opens a Vulkan device on `adapter` with NGX's device extensions when it has them, and returns whether it does.
  #[cfg(xrf_dlss_sdk)]
  fn open_upscaled(
    application: &NgxApplication,
    adapter: &wgpu::Adapter,
    descriptor: &wgpu::DeviceDescriptor<'_>,
    extensions: &[&'static CStr],
  ) -> xrf_error::XrfResult<(wgpu::Device, wgpu::Queue, bool)> {
    let mut is_supported: xrf_error::XrfResult<bool> = Ok(false);
    let (device, queue) = Self::open(adapter, descriptor, |args, hal| {
      is_supported = NgxVulkanExtensions::add_to_device(application, args, hal);
      Self::add_extensions(args, hal, extensions);
    })?;

    Ok((device, queue, is_supported?))
  }

  /// Adds `extensions` to a device being opened when `adapter` has them all.
  #[cfg(not(target_vendor = "apple"))]
  fn add_extensions(
    args: &mut CreateDeviceCallbackArgs<'_, '_, '_>,
    adapter: &wgpu::hal::vulkan::Adapter,
    extensions: &[&'static CStr],
  ) {
    let capabilities = adapter.physical_device_capabilities();

    if extensions.iter().all(|name| capabilities.supports_extension(name)) {
      for name in extensions {
        if !args.extensions.contains(name) {
          args.extensions.push(name);
        }
      }
    }
  }

  /// Opens a Vulkan device on `adapter`, to which `add` adds extensions the adapter has.
  #[cfg(not(target_vendor = "apple"))]
  fn open(
    adapter: &wgpu::Adapter,
    descriptor: &wgpu::DeviceDescriptor<'_>,
    add: impl FnOnce(&mut CreateDeviceCallbackArgs<'_, '_, '_>, &wgpu::hal::vulkan::Adapter),
  ) -> xrf_error::XrfResult<(wgpu::Device, wgpu::Queue)> {
    let failed = |error: String| xrf_error::XrfError::internal(error);
    // SAFETY: the raw adapter is used only to open a device for wgpu to adopt below.
    let hal = unsafe { adapter.as_hal::<wgpu::hal::api::Vulkan>() }
      .ok_or_else(|| failed("the adapter is not a Vulkan one".to_string()))?;
    // SAFETY: the features, limits and hints are the descriptor's, which the adapter was asked to meet; the queue
    // family is the first, which draws on every adapter wgpu exposes and which wgpu opens its own devices on; and the
    // callback only adds extension names it supports.
    let opened = unsafe {
      hal.open_with_callback(
        descriptor.required_features,
        &descriptor.required_limits,
        &descriptor.memory_hints,
        0,
        Some(Box::new(|mut args| add(&mut args, &hal))),
      )
    }
    .map_err(|error| failed(error.to_string()))?;

    // SAFETY: `opened` is the device just opened on this adapter with `descriptor`, handed whole to wgpu.
    unsafe { adapter.create_device_from_hal::<wgpu::hal::api::Vulkan>(opened, descriptor) }
      .map_err(|error| failed(error.to_string()))
  }
}

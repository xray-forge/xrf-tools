#![cfg_attr(
  xrf_dlss_sdk,
  expect(
    unsafe_code,
    reason = "opens the Vulkan instance and device NGX needs through wgpu-hal"
  )
)]

use std::path::Path;

#[cfg(xrf_dlss_sdk)]
use crate::dlss::Dlss;
use crate::dlss_task::DlssTask;
#[cfg(xrf_dlss_sdk)]
use crate::ngx::backend::ngx_vulkan_extensions::NgxVulkanExtensions;
#[cfg(xrf_dlss_sdk)]
use crate::ngx::ngx_application::NgxApplication;

/// A wgpu instance which, built with the SDK, starts its devices with DLSS: on Vulkan carrying the instance extensions
/// NGX needs and opening devices with its device extensions, on D3D12 starting NGX on an NVIDIA GPU's device.
pub struct DlssInstance {
  pub instance: wgpu::Instance,
  /// The application as NGX knows it, where DLSS is asked for: on Vulkan, where NGX was hooked into the instance and
  /// its extensions are there.
  #[cfg(xrf_dlss_sdk)]
  application: Option<NgxApplication>,
}

impl DlssInstance {
  /// NVIDIA's PCI vendor identifier, the only vendor whose GPUs NGX starts on.
  #[cfg(xrf_dlss_sdk)]
  const NVIDIA: u32 = 0x10de;

  /// An instance of `descriptor`'s backends, ready for DLSS where `is_upscaled` and the backends are Vulkan or D3D12
  /// alone, loading its runtime library from `runtime` where the application ships one.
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

  /// Starts a device on `adapter`, one of this instance's, and DLSS on it where NGX is hooked in and the adapter
  /// supports it; the device is answered while DLSS still starts.
  ///
  /// # Errors
  ///
  /// Returns wgpu's error where the device cannot be started.
  pub fn request_device(
    &self,
    adapter: &wgpu::Adapter,
    descriptor: &wgpu::DeviceDescriptor<'_>,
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
      match Self::open(application, adapter, descriptor) {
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

    let (device, queue) = pollster::block_on(adapter.request_device(descriptor))?;

    Ok((device, queue, DlssTask::none()))
  }

  /// Starts DLSS on `device` on a thread of its own.
  #[cfg(xrf_dlss_sdk)]
  fn launch(
    application: &NgxApplication,
    adapter: &wgpu::Adapter,
    (device, queue): (&wgpu::Device, &wgpu::Queue),
  ) -> DlssTask {
    let (application, adapter, device, queue) = (application.clone(), adapter.clone(), device.clone(), queue.clone());

    DlssTask::launch(move || Dlss::start(&application, &adapter, (&device, &queue)))
  }

  /// A Vulkan instance with NGX's instance extensions, where the loader has them; one without NGX otherwise.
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

  /// A Vulkan device on `adapter` with NGX's device extensions where the adapter has them, and whether it has.
  #[cfg(xrf_dlss_sdk)]
  fn open(
    application: &NgxApplication,
    adapter: &wgpu::Adapter,
    descriptor: &wgpu::DeviceDescriptor<'_>,
  ) -> xrf_error::XrfResult<(wgpu::Device, wgpu::Queue, bool)> {
    let failed = |error: String| xrf_error::XrfError::internal(error);
    // SAFETY: the raw adapter is used only to open a device for wgpu to adopt below.
    let hal = unsafe { adapter.as_hal::<wgpu::hal::api::Vulkan>() }
      .ok_or_else(|| failed("the adapter is not a Vulkan one".to_string()))?;
    let mut is_supported: xrf_error::XrfResult<bool> = Ok(false);
    // SAFETY: the features, limits and hints are the descriptor's, which the adapter was asked to meet; the queue
    // family is the first, which draws on every adapter wgpu exposes and which wgpu opens its own devices on; and the
    // callback only adds extension names it supports.
    let opened = unsafe {
      hal.open_with_callback(
        descriptor.required_features,
        &descriptor.required_limits,
        &descriptor.memory_hints,
        0,
        Some(Box::new(|mut args| {
          is_supported = NgxVulkanExtensions::add_to_device(application, &mut args, &hal);
        })),
      )
    }
    .map_err(|error| failed(error.to_string()))?;
    let is_supported: bool = is_supported?;
    // SAFETY: `opened` is the device just opened on this adapter with `descriptor`, handed whole to wgpu.
    let (device, queue) = unsafe { adapter.create_device_from_hal::<wgpu::hal::api::Vulkan>(opened, descriptor) }
      .map_err(|error| failed(error.to_string()))?;

    Ok((device, queue, is_supported))
  }
}

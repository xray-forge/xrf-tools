#[cfg(xrf_dlss_sdk)]
use std::sync::{Arc, Mutex};

use xrf_error::XrfResult;

#[cfg(xrf_dlss_sdk)]
use crate::ngx::{ngx_application::NgxApplication, sdk::ngx_sdk::NgxSdk, sdk::ngx_sdk_guard::NgxSdkGuard};
use crate::reconstruction::dlss_ray_reconstructor::DlssRayReconstructor;
use crate::reconstruction::dlss_ray_settings::DlssRaySettings;
use crate::upscaler::dlss_upscaler::DlssUpscaler;
use crate::upscaler::dlss_upscaler_settings::DlssUpscalerSettings;

/// DLSS started on a device, from which each view creates its upscaler or ray reconstructor.
///
/// Cheap to clone; clones share one NGX.
#[derive(Clone)]
pub struct Dlss {
  #[cfg(xrf_dlss_sdk)]
  sdk: Arc<Mutex<NgxSdk>>,
  #[cfg(xrf_dlss_sdk)]
  adapter: wgpu::Adapter,
  #[cfg(xrf_dlss_sdk)]
  device: wgpu::Device,
  #[cfg(xrf_dlss_sdk)]
  queue: wgpu::Queue,
  #[cfg(not(xrf_dlss_sdk))]
  never: std::convert::Infallible,
}

impl Dlss {
  /// Whether this build includes DLSS: the `sdk` feature on a target NVIDIA ships the SDK for.
  pub const IS_BUILT: bool = cfg!(xrf_dlss_sdk);

  /// File name of NGX's super resolution runtime library, which an application ships with ray reconstruction's beside
  /// it.
  pub const RUNTIME_LIBRARY: &'static str = if cfg!(target_os = "windows") {
    "nvngx_dlss.dll"
  } else {
    "libnvidia-ngx-dlss.so.310.9.16"
  };

  /// Starts NGX on a D3D12 device, or on a Vulkan one opened with NGX's extensions; returns `None` when the GPU or
  /// driver has no DLSS.
  #[cfg(xrf_dlss_sdk)]
  pub(crate) fn start(
    application: &NgxApplication,
    adapter: &wgpu::Adapter,
    (device, queue): (&wgpu::Device, &wgpu::Queue),
  ) -> Option<Self> {
    match NgxSdk::start(application, device) {
      Ok(sdk) => Some(Self {
        sdk: Arc::new(Mutex::new(sdk)),
        adapter: adapter.clone(),
        device: device.clone(),
        queue: queue.clone(),
      }),
      Err(error) => {
        log::info!("DLSS is unavailable: {error}");

        None
      }
    }
  }

  /// Releases dropped features whose work the device has finished, taking NGX's lock only when there are any.
  #[cfg(xrf_dlss_sdk)]
  pub(crate) fn release_dropped(&self) {
    let has_finished: bool = self
      .sdk
      .lock()
      .unwrap_or_else(std::sync::PoisonError::into_inner)
      .has_finished();

    if has_finished {
      NgxSdkGuard::lock(&self.sdk).release_finished();
    }
  }

  /// Returns whether the GPU and driver also support ray reconstruction.
  pub fn has_ray_reconstruction(&self) -> bool {
    #[cfg(xrf_dlss_sdk)]
    {
      self
        .sdk
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .has_ray_reconstruction
    }

    #[cfg(not(xrf_dlss_sdk))]
    match self.never {}
  }

  /// Creates a ray reconstructor for one view, whose colour must be linear light already exposed.
  ///
  /// # Errors
  ///
  /// Returns NGX's error when it cannot create the reconstructor.
  pub fn create_ray_reconstructor(&self, settings: DlssRaySettings) -> XrfResult<DlssRayReconstructor> {
    #[cfg(xrf_dlss_sdk)]
    {
      DlssRayReconstructor::new((&self.sdk, &self.adapter), (&self.device, &self.queue), settings)
    }

    #[cfg(not(xrf_dlss_sdk))]
    {
      let _ = settings;

      match self.never {}
    }
  }

  /// Creates an upscaler for one view.
  ///
  /// # Errors
  ///
  /// Returns NGX's error when it cannot create the upscaler.
  pub fn create_upscaler(&self, settings: DlssUpscalerSettings) -> XrfResult<DlssUpscaler> {
    #[cfg(xrf_dlss_sdk)]
    {
      DlssUpscaler::new((&self.sdk, &self.adapter), (&self.device, &self.queue), settings)
    }

    #[cfg(not(xrf_dlss_sdk))]
    {
      let _ = settings;

      match self.never {}
    }
  }
}

#[cfg(test)]
mod tests {
  use super::Dlss;

  #[test]
  fn is_built_where_the_sdk_is_asked_for_and_ships() {
    let is_shipped: bool = cfg!(all(target_arch = "x86_64", any(windows, target_os = "linux")));

    assert_eq!(Dlss::IS_BUILT, cfg!(feature = "sdk") && is_shipped);
  }
}
